use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use laravel::cache;
use laravel::container::singleton;
use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};
use laravel::prelude::*;
use laravel::str;
use laravel::task;
use tokio::sync::watch;

use crate::actions::payloads::Payloads;
use crate::actions::readers::Readers;
use crate::models::{Environment, Flag, FlagEnvironment, SavedGroup, SdkConnection, TargetingRule};

/// One counter for every environment: writes are rare next to reads, so rebuilding them all
/// beats working out which environment a write touched.
pub const VERSION: &str = "sdk:payload:version";

/// The current payload version. A missing counter starts at the current time, in microseconds, so
/// it never comes back to a number that a payload in some process's memory has.
pub async fn version() -> laravel::Result<i64> {
    if let Some(version) = cache::get(VERSION).await? {
        return Ok(version);
    }

    let start = laravel::now().timestamp().as_microsecond();
    cache::add(VERSION, start, 30.days()).await?;

    Ok(cache::get(VERSION).await?.unwrap_or(start))
}

/// Every process rebuilds its payloads in its next tick. A missing counter can stay missing, since
/// that tick starts it at a new number. The change is already saved, so a cache that's down doesn't
/// fail it. The tick that finds the cache back bumps for it.
pub async fn bump() -> laravel::Result<()> {
    let watch = laravel::resolve::<PayloadWatch>().await?;
    watch.answer(cache::increment(VERSION, 1)).await;

    Ok(())
}

/// The payload version, `None` while the cache is down, and when it was asked for.
#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub version: Option<i64>,
    pub asked: Instant,
}

impl Reading {
    pub async fn take() -> laravel::Result<Self> {
        let watch = laravel::resolve::<PayloadWatch>().await?;
        let asked = Instant::now();
        let version = if watch.cache_is_down.load(Ordering::SeqCst) {
            None
        } else {
            watch.answer(version()).await
        };

        Ok(Self { version, asked })
    }

    /// Whether a payload from this reading has every change that was live at the other. A later
    /// reading's does, whatever the versions. Otherwise readers with the versions from before and
    /// after a publish would keep replacing each other's builds. While the cache is down nobody
    /// knows the version, and any payload will do.
    pub fn covers(self, other: Self) -> bool {
        other.version.is_none() || self.version == other.version || self.asked > other.asked
    }
}

/// Wakes this process's open payload streams. One tick reads the version for every stream, instead
/// of each stream polling on its own.
pub struct PayloadWatch {
    sender: watch::Sender<Reading>,
    /// Set by the first call the cache fails, so that readers stop waiting for it, and cleared by
    /// the tick that finds it back.
    cache_is_down: AtomicBool,
    /// Names this process's rows in `open_streams`.
    process: String,
    open: Arc<Mutex<BTreeMap<u64, usize>>>,
}

impl PayloadWatch {
    pub fn subscribe(&self) -> watch::Receiver<Reading> {
        self.sender.subscribe()
    }

    /// How many streams are listening in this process.
    pub fn streams(&self) -> usize {
        self.sender.receiver_count()
    }

    /// Counts a stream open on the connection until the returned guard drops.
    pub fn open(&self, connection_id: u64) -> OpenStream {
        *lock(&self.open).entry(connection_id).or_default() += 1;

        OpenStream {
            open: Arc::clone(&self.open),
            connection_id,
        }
    }

    /// This process's open streams per connection, leaving out connections with none.
    pub fn open_counts(&self) -> BTreeMap<u64, usize> {
        lock(&self.open).clone()
    }

    pub fn process(&self) -> &str {
        &self.process
    }

    /// The cache's answer, or `None` when it fails or takes over a second.
    async fn answer<T>(&self, call: impl Future<Output = laravel::Result<T>>) -> Option<T> {
        match task::timeout(1.second(), call).await.flatten() {
            Ok(answer) => Some(answer),
            Err(error) => {
                if !self.cache_is_down.swap(true, Ordering::SeqCst) {
                    laravel::report(error.context("apps get the payloads in memory until the cache is back"));
                }

                None
            }
        }
    }

    /// Waits without the limit `answer` has. Redis' driver replaces a connection that went silent
    /// only after a call has waited 5 seconds on it.
    async fn look_for_the_cache(&self) -> laravel::Result<()> {
        if !self.cache_is_down.load(Ordering::SeqCst) || version().await.is_err() {
            return Ok(());
        }

        tracing::info!("The cache is back");
        // Cleared first, so a bump that fails from here on sets it again...
        self.cache_is_down.store(false, Ordering::SeqCst);

        bump().await
    }
}

/// One open stream, counted until it drops.
pub struct OpenStream {
    open: Arc<Mutex<BTreeMap<u64, usize>>>,
    connection_id: u64,
}

impl Drop for OpenStream {
    fn drop(&mut self) {
        let mut open = lock(&self.open);
        if let Some(streams) = open.get_mut(&self.connection_id) {
            *streams -= 1;
            if *streams == 0 {
                open.remove(&self.connection_id);
            }
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[singleton]
async fn payload_watch() -> laravel::Result<PayloadWatch> {
    Ok(PayloadWatch {
        // Streams wait for the first tick, so none sees this one.
        sender: watch::Sender::new(Reading {
            version: None,
            asked: Instant::now(),
        }),
        cache_is_down: AtomicBool::new(false),
        process: str::random(16),
        open: Arc::default(),
    })
}

/// The `watch-sdk-payloads` tick. It has a change's payloads ready before the streams tell of it. It
/// wakes them on every run, changed or not, so each also checks its age and its connection once a
/// second.
pub async fn watch(
    watch: Inject<PayloadWatch>,
    readers: Inject<Readers>,
    payloads: Inject<Payloads>,
) -> laravel::Result<()> {
    watch.look_for_the_cache().await?;
    let reading = Reading::take().await?;
    readers.refresh().await;
    if let Some(scopes) = readers.scopes() {
        payloads.prepare(reading, scopes).await?;
    }
    watch.sender.send_replace(reading);

    Ok(())
}

/// Stops a deleted connection's key at once in this process. The others find out in their next tick.
#[listener]
pub async fn sdk_connection_deleted(event: Event<Deleted<SdkConnection>>, readers: Inject<Readers>) {
    readers.forget(|connection| connection.id == event.model.id);
}

/// The database deletes an environment's connections with it, and no listener hears of those.
#[listener]
pub async fn connections_deleted_with_their_environment(event: Event<Deleted<Environment>>, readers: Inject<Readers>) {
    readers.forget(|connection| connection.environment_id == event.model.id);
}

/// Writes a listener per model event that can change a payload. `SdkConnection` isn't here:
/// nothing about connections is in the payload. Rows and rules have their own listeners below.
macro_rules! bump_on {
    ($($name:ident: $event:ty),* $(,)?) => {
        $(
            #[listener]
            pub async fn $name(_: Event<$event>) -> laravel::Result<()> {
                bump().await
            }
        )*
    };
}

bump_on! {
    flag_created: Created<Flag>,
    flag_updated: Updated<Flag>,
    flag_deleted: Deleted<Flag>,
    environment_created: Created<Environment>,
    environment_updated: Updated<Environment>,
    environment_deleted: Deleted<Environment>,
    // Created too: a rule may name the key before the group exists.
    saved_group_created: Created<SavedGroup>,
    saved_group_updated: Updated<SavedGroup>,
    saved_group_deleted: Deleted<SavedGroup>,
}

/// Bumps only for a row of its flag's live revision: a draft's rows reach no app until it's
/// published, which moves the flag's pointer and bumps through `flag_updated`.
async fn bump_if_live(row: &FlagEnvironment) -> laravel::Result<()> {
    let live = Flag::query()
        .filter(Flag::id.eq(row.flag_id) & Flag::published_revision_id.eq(row.flag_revision_id))
        .exists()
        .await?;
    if live {
        bump().await?;
    }

    Ok(())
}

async fn bump_if_rule_live(rule: &TargetingRule) -> laravel::Result<()> {
    match FlagEnvironment::find(rule.flag_environment_id).await? {
        Some(row) => bump_if_live(&row).await,
        // Gone with its row, whose own delete decided.
        None => Ok(()),
    }
}

/// Writes a listener per row or rule event, each bumping only for the live revision.
macro_rules! bump_if_live_on {
    ($check:ident, $($name:ident: $event:ty),* $(,)?) => {
        $(
            #[listener]
            pub async fn $name(event: Event<$event>) -> laravel::Result<()> {
                $check(&event.model).await
            }
        )*
    };
}

bump_if_live_on! {
    bump_if_live,
    flag_environment_created: Created<FlagEnvironment>,
    flag_environment_updated: Updated<FlagEnvironment>,
    flag_environment_deleted: Deleted<FlagEnvironment>,
}

bump_if_live_on! {
    bump_if_rule_live,
    targeting_rule_created: Created<TargetingRule>,
    targeting_rule_updated: Updated<TargetingRule>,
    targeting_rule_deleted: Deleted<TargetingRule>,
}
