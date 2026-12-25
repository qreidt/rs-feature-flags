use std::collections::HashMap;
use std::io::Write;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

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
use crate::evaluation::Payload;
use crate::listeners::sdk_payloads::Reading;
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

struct Build {
    version: Option<i64>,
    started: Instant,
    /// Bounds how long a write goes unseen if its process dies before moving the version.
    expires_at: Timestamp,
    payload: OnceCell<laravel::Result<Arc<ServedPayload>>>,
}

impl Build {
    /// Whether the payload has every change the reader must see. One started after the reader
    /// asked for the version does, whatever its own version. Otherwise readers with the versions
    /// from before and after a publish would keep replacing each other's builds. While the cache
    /// is down nobody knows the version, and any payload will do.
    fn serves(&self, reading: Reading) -> bool {
        reading.version.is_none() || self.version == reading.version || self.started > reading.asked
    }
}

/// By environment and project, `None` for every project.
type Builds = HashMap<(u64, Option<u64>), Arc<Build>>;

/// The newest payload this process built for each environment and project. Readers that need the
/// same one at once share its build, and its error when it fails, so none waits to fail in turn.
#[derive(Default)]
pub struct Payloads(Mutex<Builds>);

#[singleton]
async fn payloads() -> laravel::Result<Payloads> {
    Ok(Payloads::default())
}

impl Payloads {
    /// The payload of an environment, or of one project in it, as it is now.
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
        let build = self.join(reading, (environment_id, project_id));
        let payload = build
            .payload
            .get_or_init(|| serve(environment_id, project_id))
            .await
            .clone();
        if payload.is_err() {
            self.builds().retain(|_, kept| !Arc::ptr_eq(kept, &build));
        }

        payload
    }

    fn join(&self, reading: Reading, key: (u64, Option<u64>)) -> Arc<Build> {
        let now = laravel::now();
        let mut builds = self.builds();
        if let Some(build) = builds.get(&key)
            && build.expires_at > now.timestamp()
            && build.serves(reading)
        {
            return Arc::clone(build);
        }

        let build = Arc::new(Build {
            version: reading.version,
            started: Instant::now(),
            expires_at: now.plus(1.hours()).timestamp(),
            payload: OnceCell::new(),
        });
        // Nobody may ask for a deleted environment's payload again...
        builds.retain(|_, build| build.expires_at > now.timestamp());
        builds.insert(key, Arc::clone(&build));

        build
    }

    fn builds(&self) -> MutexGuard<'_, Builds> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

async fn serve(environment_id: u64, project_id: Option<u64>) -> laravel::Result<Arc<ServedPayload>> {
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
