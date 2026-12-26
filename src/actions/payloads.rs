use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::{Read, Write};
use std::mem;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use laravel::axum::body::Bytes;
use laravel::cache;
use laravel::container::singleton;
use laravel::prelude::*;
use laravel::task;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use tokio::sync::OnceCell;

use crate::actions::flag_definitions;
use crate::actions::readers::Scope;
use crate::evaluation::{FlagDefinition, Payload, SavedGroups};
use crate::listeners::sdk_payloads::{self, PayloadWatch, Reading};
use crate::models::Environment;

/// A payload as apps receive it, written, compressed and hashed once for every request and stream.
pub struct ServedPayload {
    /// What the JSON says, for evaluations.
    pub payload: Payload,
    full: Body,
    without_groups: Body,
    /// Of the full payload. Weak, because every copy shares it.
    pub etag: String,
}

/// The same JSON twice.
pub struct Body {
    pub json: Bytes,
    pub gzip: Bytes,
}

impl Body {
    fn write(content: &impl Serialize) -> laravel::Result<Self> {
        let json = serde_json::to_vec(content)?;
        let mut gzip = GzEncoder::new(Vec::new(), Compression::default());
        gzip.write_all(&json)?;

        Ok(Self {
            json: json.into(),
            gzip: gzip.finish()?.into(),
        })
    }
}

/// A `Payload` for an app that has its groups already. A payload that needs none has empty `saved_groups` instead.
#[derive(Serialize)]
struct WithoutGroups<'a> {
    environment: &'a str,
    features: &'a BTreeMap<String, FlagDefinition>,
    groups_version: &'a str,
}

fn fingerprint(json: &[u8]) -> String {
    hex::encode(&Sha256::digest(json)[..16])
}

impl ServedPayload {
    fn new(payload: Payload, full: Body) -> laravel::Result<Self> {
        let without_groups = Body::write(&WithoutGroups {
            environment: &payload.environment,
            features: &payload.features,
            groups_version: &payload.groups_version,
        })?;

        Ok(Self {
            etag: format!("W/\"{}\"", fingerprint(&full.json)),
            payload,
            full,
            without_groups,
        })
    }

    fn write(
        environment: String,
        features: BTreeMap<String, FlagDefinition>,
        saved_groups: SavedGroups,
    ) -> laravel::Result<Self> {
        let payload = Payload {
            environment,
            features,
            groups_version: fingerprint(&serde_json::to_vec(&saved_groups)?),
            saved_groups,
        };
        let full = Body::write(&payload)?;

        Self::new(payload, full)
    }

    /// What to send an app that has the groups of this version. Any other version, or none, gets everything.
    pub fn body(&self, groups_version: Option<&str>) -> &Body {
        if groups_version == Some(self.payload.groups_version.as_str()) {
            &self.without_groups
        } else {
            &self.full
        }
    }

    /// The cache holds JSON, so the compressed copy goes there as text.
    fn pack(&self) -> String {
        BASE64.encode(&self.full.gzip)
    }

    /// Takes any JSON. A type that the cache fails to read would pass for an outage.
    fn unpack(packed: Value) -> laravel::Result<Self> {
        let gzip = BASE64.decode(serde_json::from_value::<String>(packed)?)?;
        let mut json = Vec::new();
        GzDecoder::new(gzip.as_slice()).read_to_end(&mut json)?;

        let payload = serde_json::from_slice(&json)?;
        let full = Body {
            json: json.into(),
            gzip: gzip.into(),
        };

        Self::new(payload, full)
    }
}

/// Where the first process to build a version's payload leaves it for the others, for a minute. Each version has a place
/// of its own, so an old payload can't replace a newer one. Rename this in a release that changes the JSON, or its
/// servers could take what the release before it stored.
pub fn shared_key(version: i64, (environment_id, project_id): Scope) -> String {
    let project = project_id.map_or_else(|| "all".to_owned(), |id| id.to_string());

    format!("sdk:payload:v2:{version}:{environment_id}:{project}")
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
                let payload = Box::pin(obtain(build.reading, scope)).await.map(Arc::new);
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

/// Takes the payload another process built for the same version, or builds it and leaves it for them.
async fn obtain(reading: Reading, scope: Scope) -> laravel::Result<ServedPayload> {
    let Some(version) = reading.version else {
        return build(scope).await;
    };

    let (watch, key) = (laravel::resolve::<PayloadWatch>().await?, shared_key(version, scope));
    if let Some(packed) = watch.answer(cache::get(&key)).await.flatten() {
        match task::spawn_blocking(|| ServedPayload::unpack(packed)).await? {
            Ok(payload) => return Ok(payload),
            Err(error) => laravel::report(error.context(format!("the payload at `{key}` can't be read"))),
        }
    }

    let payload = build(scope).await?;
    watch.answer(cache::put(&key, payload.pack(), 1.minute())).await;

    Ok(payload)
}

async fn build((environment_id, project_id): Scope) -> laravel::Result<ServedPayload> {
    let (environment, features, saved_groups) = task::timeout(10.seconds(), async {
        let environment = Environment::find_or_fail(environment_id).await?;
        let features = flag_definitions::for_environment(&environment, project_id).await?;
        let saved_groups = flag_definitions::saved_groups(features.values()).await?;

        Ok::<_, laravel::Error>((environment.key, features, saved_groups))
    })
    .await??;

    // Compressing a large payload takes milliseconds, which would hold up this thread's requests...
    task::spawn_blocking(|| ServedPayload::write(environment, features, saved_groups)).await?
}
