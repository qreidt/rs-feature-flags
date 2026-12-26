use std::collections::{BTreeSet, HashMap};
use std::mem;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use laravel::container::singleton;
use laravel::db;
use laravel::prelude::*;
use laravel::task;

use crate::models::SdkConnection;

/// An environment, or one project in it.
pub type Scope = (u64, Option<u64>);

/// Who reads payloads, as this process last found them in the database. The `watch-sdk-payloads` tick asks once a
/// second, so requests don't have to.
#[derive(Default)]
pub struct Readers(Mutex<Known>);

#[derive(Default)]
struct Known {
    /// By client key.
    connections: HashMap<String, Arc<SdkConnection>>,
    /// What the connections and the API keys read.
    scopes: BTreeSet<Scope>,
    /// When the database was asked for these, `None` before its first answer.
    asked: Option<Instant>,
    /// How often `forget` was called.
    forgets: usize,
    /// Whether the last question got no answer, so that an outage is reported once.
    unanswered: bool,
}

#[singleton]
async fn readers() -> laravel::Result<Readers> {
    Ok(Readers::default())
}

impl Readers {
    /// The connection with a client key. One made since the last tick is looked up, and a key nobody has is a 404.
    pub async fn connection(&self, client_key: &str) -> laravel::Result<Arc<SdkConnection>> {
        if let Some(connection) = self.known().connections.get(client_key) {
            return Ok(Arc::clone(connection));
        }

        let connection = SdkConnection::query()
            .filter(SdkConnection::client_key.eq(client_key))
            .first_or_fail()
            .await?;

        Ok(Arc::new(connection))
    }

    /// Whether the connection was deleted: the database was asked after `since` and didn't have it.
    pub fn lost(&self, connection: &SdkConnection, since: Instant) -> bool {
        let known = self.known();

        known.asked.is_some_and(|asked| asked > since) && !known.connections.contains_key(&connection.client_key)
    }

    /// Every environment and project that somebody reads, `None` before the database's first answer.
    pub fn scopes(&self) -> Option<BTreeSet<Scope>> {
        let known = self.known();

        known.asked.map(|_| known.scopes.clone())
    }

    /// Asks the database again. If it takes over a second, this process goes on with what it knows.
    pub async fn refresh(&self) {
        let (asked, forgets) = (Instant::now(), self.known().forgets);
        let answer = task::timeout(1.second(), async {
            task::try_join!(
                SdkConnection::query().get(),
                db::table("api_keys")
                    .select(["environment_id", "project_id"])
                    .distinct()
                    .get::<Scope>(),
            )
        })
        .await
        .flatten();

        match answer {
            Ok((connections, keys)) => {
                let mut known = self.known();
                known.unanswered = false;
                // A connection deleted meanwhile may still be in the answer. It won't be in the next one.
                if known.forgets != forgets {
                    return;
                }
                known.asked = Some(asked);
                known.scopes = connections
                    .iter()
                    .map(|connection| (connection.environment_id, connection.project_id))
                    .chain(keys)
                    .collect();
                known.connections = connections
                    .into_iter()
                    .map(|connection| (connection.client_key.clone(), Arc::new(connection)))
                    .collect();
            }
            Err(error) => {
                if !mem::replace(&mut self.known().unanswered, true) {
                    laravel::report(error.context("client keys stay as they are until the database answers"));
                }
            }
        }
    }

    /// Takes out the deleted connections, so their keys stop here before the next tick.
    pub fn forget(&self, deleted: impl Fn(&SdkConnection) -> bool) {
        let mut known = self.known();
        known.connections.retain(|_, connection| !deleted(connection));
        known.forgets += 1;
    }

    fn known(&self) -> MutexGuard<'_, Known> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
