use std::fs::{File, OpenOptions};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use laravel::Application;
use laravel::cache;
use laravel::config::database::Source;
use laravel::db;
use laravel::foundation::ApplicationBuilder;
use laravel::str;
use laravel::testing::MakesConsoleRequests;
use laravel::time::ToSpan;
use url::Url;

use crate::listeners::sdk_payloads;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    committing().refresh_database()
}

fn committing() -> ApplicationBuilder {
    crate::configure().for_testing(env!("CARGO_MANIFEST_DIR")).with_envs([
        ("APP_ENV", "testing"),
        ("APP_DEBUG", "true"),
        ("BCRYPT_ROUNDS", "4"),
        ("BROADCAST_CONNECTION", "discard"),
        ("CACHE_STORE", "memory"),
        ("FEATURE_STORE", "memory"),
        ("INERTIA_SSR", "false"),
        ("MAIL_MAILER", "log"),
        ("OTEL_SDK_DISABLED", "true"),
        ("QUEUE_CONNECTION", "sync"),
        ("SEARCH_ENGINE", "database"),
        ("SESSION_DRIVER", "memory"),
        ("SMS_SENDER", "log"),
        ("WORKFLOW_STORE", "memory"),
    ])
}

const CONCURRENCY_DATABASE: &str = "test-rs-feature-flags-concurrency-";

/// One of the four databases concurrency tests share, held until every application on it is gone.
#[derive(Clone)]
struct Lease {
    number: usize,
    /// Keeps this test's cached values apart, so nothing has to flush a developer's Redis.
    cache_prefix: String,
    _lock: Arc<File>,
}

impl Lease {
    /// Waits for a free database. Four tests at once stay under PostgreSQL's 100 connections.
    fn take() -> Self {
        let directory = std::env::temp_dir().join("rs-feature-flags-concurrency");
        std::fs::create_dir_all(&directory).expect("the lock directory can be created");

        loop {
            for number in 1..=4 {
                let lock = OpenOptions::new()
                    .create(true)
                    .truncate(false)
                    .write(true)
                    .open(directory.join(format!("{number}.lock")))
                    .expect("the lock file opens");
                if lock.try_lock().is_ok() {
                    return Self {
                        number,
                        cache_prefix: format!("test-{}:", str::random(16)),
                        _lock: Arc::new(lock),
                    };
                }
            }
            thread::sleep(Duration::from_millis(50));
        }
    }
}

/// An application whose writes commit, for tests whose requests race. `configure` can't race them:
/// it runs a test on one connection, in a transaction that never commits. Start such a test with
/// `migrate_fresh`, since the last one's rows are still there. The cache is in Redis, as it is in
/// production, since `another_instance` has to see it.
pub fn concurrent() -> ApplicationBuilder {
    on_database(Lease::take())
}

/// Another instance of a `concurrent` application, on the same database and cache, as a second
/// server is.
pub async fn another_instance(app: &Application) -> Application {
    let lease = app.resolve::<Lease>().await;

    on_database(Lease::clone(&lease)).create()
}

fn on_database(lease: Lease) -> ApplicationBuilder {
    let database = format!("{CONCURRENCY_DATABASE}{}", lease.number);

    committing()
        .with_envs([("CACHE_STORE", "redis"), ("CACHE_PREFIX", lease.cache_prefix.as_str())])
        .with_config(move |config, _| {
            let connection = config
                .database
                .connections
                .get_mut(&config.database.default)
                .expect("the default connection is defined");
            let Source::Url(url) = &mut connection.source else {
                panic!("concurrency tests need a DATABASE_URL");
            };
            let mut parsed = Url::parse(url).expect("DATABASE_URL is a URL");
            parsed.set_path(&database);
            *url = parsed.into();
        })
        .with_services(move |app| {
            app.instance(lease);
        })
}

/// Rebuilds a `concurrent` application's database, empty. It refuses any other application, whose
/// tables this would drop.
pub async fn migrate_fresh(app: &Application) {
    let database = &app.config().database;
    let ours = matches!(
        database.connections.get(&database.default).map(|connection| &connection.source),
        Some(Source::Url(url)) if url.contains(&format!("/{CONCURRENCY_DATABASE}")),
    );
    assert!(ours, "only a concurrency test's database may be rebuilt");

    app.command("migrate:fresh --force").await.assert_successful();
}

/// Counts this application's reads of `table` from here on.
pub fn count_reads_of(table: &str) -> Arc<AtomicUsize> {
    let reads = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&reads);
    let from = format!("from \"{table}\"");
    db::listen(move |query| {
        let sql = query.sql.to_lowercase();
        if sql.starts_with("select") && sql.contains(&from) {
            counted.fetch_add(1, Ordering::Relaxed);
        }
    });

    reads
}

/// Makes every call for the payload version fail, as they do while the cache is down.
pub async fn take_the_cache_down() -> laravel::Result<()> {
    cache::put(sdk_payloads::VERSION, "unreadable", 1.hour()).await
}

/// While it lives, queries fail.
pub struct FailingQueries(Arc<AtomicBool>);

pub fn take_the_database_down() -> FailingQueries {
    fail_queries(|_| true)
}

/// Fails the queries whose SQL `fails` picks, until the returned guard drops.
pub fn fail_queries(fails: impl Fn(&str) -> bool + Send + Sync + 'static) -> FailingQueries {
    let failing = Arc::new(AtomicBool::new(true));
    let still_failing = Arc::clone(&failing);
    db::manager().before_executing(move |query| {
        if still_failing.load(Ordering::Relaxed) && fails(&query.sql) {
            return Err(laravel::Error::msg("the database is down"));
        }

        Ok(())
    });

    FailingQueries(failing)
}

impl Drop for FailingQueries {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Relaxed);
    }
}
