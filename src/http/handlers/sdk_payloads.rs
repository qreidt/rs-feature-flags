use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError, Weak};

use laravel::cache;
use laravel::container::singleton;
use laravel::prelude::*;
use sha2::{Digest, Sha256};
use tokio::sync::OnceCell;

use crate::actions::flag_definitions;
use crate::actions::reader_usage::ReaderId;
use crate::evaluation::Payload;
use crate::listeners::sdk_payloads;
use crate::models::SdkConnection;

/// The connection is looked up on every request, outside the cache, so a deleted key stops at once.
pub async fn show(mut connection: SdkConnection) -> laravel::Result<Json<Payload>> {
    ReaderId::SdkConnection(connection.id).name();
    let version = sdk_payloads::version().await?;

    Ok(Json(payload(&mut connection, version).await?))
}

type Build = OnceCell<laravel::Result<Payload>>;

/// The payloads this process is reading or building, by cache key. Requests that need the same one
/// at once share the work, and its error when it fails, so none of them waits to fail in turn.
#[derive(Default)]
pub struct PayloadBuilds(Mutex<HashMap<String, Weak<Build>>>);

#[singleton]
async fn payload_builds() -> laravel::Result<PayloadBuilds> {
    Ok(PayloadBuilds::default())
}

impl PayloadBuilds {
    /// The build under way for `key`, or a new one. It's forgotten once no request holds it.
    fn join(&self, key: &str) -> Arc<Build> {
        let mut builds = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(build) = builds.get(key).and_then(Weak::upgrade) {
            return build;
        }

        let build = Arc::new(Build::new());
        builds.retain(|_, build| build.strong_count() > 0);
        builds.insert(key.to_owned(), Arc::downgrade(&build));

        build
    }
}

/// The connection's payload as of `version`, from the cache when another request built it.
pub async fn payload(connection: &mut SdkConnection, version: i64) -> laravel::Result<Payload> {
    connection.load(SdkConnection::environment).await?;
    let environment = &connection.environment;
    let project = connection.project_id.map_or("all".to_owned(), |id| id.to_string());
    let key = format!("sdk:payload:{}:{project}:{version}", environment.id);

    let build = laravel::resolve::<PayloadBuilds>().await?.join(&key);
    build
        .get_or_init(|| {
            cache::remember(&key, 1.hour(), async || {
                let features = flag_definitions::for_environment(environment, connection.project_id).await?;
                let saved_groups = flag_definitions::saved_groups(features.values()).await?;

                Ok(Payload {
                    environment: environment.key.clone(),
                    features,
                    saved_groups,
                })
            })
        })
        .await
        .clone()
}

/// The ETag that `CacheHeaders::etag` gives the payload's response, so a stream can name the
/// payload an app should hold.
pub fn etag(payload: &Payload) -> laravel::Result<String> {
    let body = serde_json::to_vec(payload)?;

    Ok(format!("\"{}\"", hex::encode(&Sha256::digest(&body)[..16])))
}
