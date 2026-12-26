use std::collections::{BTreeSet, HashMap};
use std::io::Write;
use std::mem;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use flate2::Compression;
use flate2::write::GzEncoder;
use laravel::axum::body::Bytes;
use laravel::container::singleton;
use laravel::prelude::*;
use laravel::task;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};
use tokio::sync::OnceCell;

use crate::actions::flag_definitions;
use crate::actions::readers::Scope;
use crate::evaluation::Payload;
use crate::listeners::sdk_payloads::{self, Reading};
use crate::models::Environment;

/// A payload as apps receive it, written, compressed and hashed once for every request and stream.
pub struct ServedPayload {
    /// What the JSON says, for evaluations.
    pub payload: Payload,
    pub json: Bytes,
    /// The same JSON, compressed.
    pub gzip: Bytes,
    /// Weak, because the plain and the compressed copy share it.
    pub etag: String,
}

/// A payload being built. Readers that need it at once share the build, and its error when it fails, so none waits to
/// fail in turn.
struct Build {
    /// Taken before the build began.
    reading: Reading,
    payload: OnceCell<laravel::Result<Arc<ServedPayload>>>,
}

struct Finished {
    reading: Reading,
    /// Bounds how long a write goes unseen if its process dies before moving the version.
    expires_at: Timestamp,
    payload: Arc<ServedPayload>,
}

/// One environment's payload, or one project's in it.
#[derive(Default)]
struct Slot {
    /// The newest that was built. It stays until the next one is ready, also when that one fails.
    finished: Option<Finished>,
    running: Option<Arc<Build>>,
    /// Whether the tick's last build failed, so that it's reported once.
    failing: bool,
}

impl Slot {
    /// The running build, unless it began too early for the reading.
    fn join(&mut self, reading: Reading) -> Arc<Build> {
        match &self.running {
            Some(build) if build.reading.covers(reading) => Arc::clone(build),
            _ => self.start(reading),
        }
    }

    fn start(&mut self, reading: Reading) -> Arc<Build> {
        let build = Arc::new(Build {
            reading,
            payload: OnceCell::new(),
        });

        Arc::clone(self.running.insert(build))
    }

    /// An older build can finish after a newer one, and then changes nothing.
    fn finish(&mut self, build: &Arc<Build>, payload: &laravel::Result<Arc<ServedPayload>>) {
        self.running.take_if(|running| Arc::ptr_eq(running, build));
        let newest = self
            .finished
            .as_ref()
            .is_none_or(|finished| finished.reading.asked < build.reading.asked);
        if let Ok(payload) = payload
            && newest
        {
            self.finished = Some(Finished {
                reading: build.reading,
                expires_at: laravel::now().plus(1.hours()).timestamp(),
                payload: Arc::clone(payload),
            });
        }
    }
}

/// The payloads in this process's memory. The `watch-sdk-payloads` tick keeps those in use up to date.
#[derive(Default)]
pub struct Payloads(Mutex<HashMap<Scope, Slot>>);

#[singleton]
async fn payloads() -> laravel::Result<Payloads> {
    Ok(Payloads::default())
}

impl Payloads {
    /// The payload of an environment, or of one project in it, from memory. The tick keeps it up to date. If there's
    /// none yet, this waits for it.
    pub async fn ready(&self, environment_id: u64, project_id: Option<u64>) -> laravel::Result<Arc<ServedPayload>> {
        let ready = self
            .slots()
            .get(&(environment_id, project_id))
            .and_then(|slot| slot.finished.as_ref())
            .map(|finished| Arc::clone(&finished.payload));

        match ready {
            Some(payload) => Ok(payload),
            None => self.current(environment_id, project_id).await,
        }
    }

    /// The payload as it is now, for a reader that can't wait for the next tick.
    pub async fn current(&self, environment_id: u64, project_id: Option<u64>) -> laravel::Result<Arc<ServedPayload>> {
        self.as_of(Reading::take().await?, environment_id, project_id).await
    }

    /// The payload with at least every change that was live at the reading.
    pub async fn as_of(
        &self,
        reading: Reading,
        environment_id: u64,
        project_id: Option<u64>,
    ) -> laravel::Result<Arc<ServedPayload>> {
        let scope = (environment_id, project_id);
        let build = {
            let mut slots = self.slots();
            let slot = slots.entry(scope).or_default();
            if let Some(finished) = &slot.finished
                && finished.reading.covers(reading)
            {
                return Ok(Arc::clone(&finished.payload));
            }

            slot.join(reading)
        };

        self.see_through(build, scope).await
    }

    /// Brings every payload in use up to the reading, and lets go of the others. One that can't be built stays as it is.
    pub async fn prepare(&self, reading: Reading, scopes: BTreeSet<Scope>) -> laravel::Result<()> {
        self.slots().retain(|scope, _| scopes.contains(scope));
        // Two at once leave the other threads to requests...
        task::map(scopes, 2, |scope| self.bring_up(reading, scope)).await?;

        Ok(())
    }

    async fn bring_up(&self, reading: Reading, scope: Scope) -> laravel::Result<()> {
        let expired = self.expired(reading, scope);
        let built = if expired.is_some() {
            let build = self.slots().entry(scope).or_default().start(reading);
            self.see_through(build, scope).await
        } else {
            self.as_of(reading, scope.0, scope.1).await
        };
        let failed_before = mem::replace(&mut self.slots().entry(scope).or_default().failing, built.is_err());

        match built {
            // Nobody announced this change, so the other processes don't know of it either.
            Ok(payload) if expired.is_some_and(|before| before.etag != payload.etag) => sdk_payloads::bump().await?,
            Err(error) if !failed_before => {
                laravel::report(error.context("apps keep the payload in memory until a new one can be built"));
            }
            _ => {}
        }

        Ok(())
    }

    /// The payload the reading finds up to date, if it was built over an hour ago.
    fn expired(&self, reading: Reading, scope: Scope) -> Option<Arc<ServedPayload>> {
        let slots = self.slots();
        let finished = slots.get(&scope)?.finished.as_ref()?;
        let expired = finished.reading.covers(reading) && finished.expires_at <= laravel::now().timestamp();

        expired.then(|| Arc::clone(&finished.payload))
    }

    async fn see_through(&self, build: Arc<Build>, scope: Scope) -> laravel::Result<Arc<ServedPayload>> {
        build
            .payload
            .get_or_init(async || {
                // Boxed, or every open stream would keep the room a build needs...
                let payload = task::timeout(10.seconds(), Box::pin(serve(scope))).await.flatten();
                self.slots().entry(scope).or_default().finish(&build, &payload);

                payload
            })
            .await
            .clone()
    }

    fn slots(&self) -> MutexGuard<'_, HashMap<Scope, Slot>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

async fn serve((environment_id, project_id): Scope) -> laravel::Result<Arc<ServedPayload>> {
    let environment = Environment::find_or_fail(environment_id).await?;
    let features = flag_definitions::for_environment(&environment, project_id).await?;
    let saved_groups = flag_definitions::saved_groups(features.values()).await?;
    let payload = Payload {
        environment: environment.key,
        features,
        saved_groups,
    };

    // Compressing a large payload takes milliseconds, which would hold up this thread's requests...
    task::spawn_blocking(move || write(payload)).await?
}

fn write(payload: Payload) -> laravel::Result<Arc<ServedPayload>> {
    let json = serde_json::to_vec(&payload)?;
    let mut gzip = GzEncoder::new(Vec::new(), Compression::default());
    gzip.write_all(&json)?;

    Ok(Arc::new(ServedPayload {
        payload,
        etag: format!("W/\"{}\"", hex::encode(&Sha256::digest(&json)[..16])),
        gzip: gzip.finish()?.into(),
        json: json.into(),
    }))
}
