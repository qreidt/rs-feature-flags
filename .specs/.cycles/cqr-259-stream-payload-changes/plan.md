# Plan: Stream payload changes at GET /api/sdk/{client_key}/stream

CQR-259. Planned 2026-12-11. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 5 hours. One route and handler, one service with a tick, a
refactor of the payload handler so both routes build the same body, and a line on the
connection page.

## What changes

| Area             | Today                                   | After this cycle                                                              |
|------------------|-----------------------------------------|-------------------------------------------------------------------------------|
| API routes       | `GET /api/sdk/{client_key}`             | Also `GET /api/sdk/{client_key}/stream`, server-sent `payload` events         |
| Services         | `ApiKeys` guard only                    | `PayloadWatch`, a singleton holding the latest payload version and live connections |
| Ticks            | None                                    | `watch-sdk-payloads`, every second, in server processes                      |
| Connection page  | "Endpoint" with Copy                    | "Payload URL" and, under it, "Stream URL", each with Copy                     |

No table, model or payload shape changes. The payload route answers exactly as before.

## Approach

### 1. One payload and one ETag for both routes

The stream sends the ETag that `CacheHeaders::etag()` puts on the payload response, so the
SDK can tell whether the payload it holds is current. The middleware's ETag is
`"` + the hex of the first 16 bytes of the SHA-256 of the body + `"`, and the body is the
payload serialized by `Json`.

In `src/http/handlers/sdk_payloads.rs`:

- `pub async fn payload(connection: &SdkConnection, version: i64) -> laravel::Result<Payload>`:
  today's `show` body, minus the response. It loads the environment and uses the cache key
  with the version it's given.
- `pub fn etag(payload: &Payload) -> laravel::Result<String>`: the same digest as the
  middleware, over `serde_json::to_vec(payload)`. `sha2` and `hex` are already
  dependencies.
- `show` reads `sdk_payloads::version()` and returns `Json(payload(..))`, as today.

A test checks that the stream's first ETag equals the payload response's `etag` header, so
a change in either the body or the middleware shows up as a failure.

### 2. The watcher

In `src/listeners/sdk_payloads.rs`, beside `version()` and `bump()`:

```rust
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    pub version: i64,
    pub connections: Arc<BTreeSet<u64>>,
}

pub struct PayloadWatch(watch::Sender<Snapshot>);
```

- `#[singleton] async fn payload_watch()` builds it with a default snapshot. One per
  application, so one per server process, and one per test.
- `PayloadWatch::subscribe()` returns a `watch::Receiver<Snapshot>`.
  `PayloadWatch::streams()` counts the open receivers.
- `pub async fn watch(payloads: Inject<PayloadWatch>)`, the tick: with no open stream it
  does nothing. Otherwise it reads the version and the ids of every SDK connection, and
  sends a new snapshot. It sends on every tick, changed or not, so each stream wakes once
  a second to check its own age and its connection.
- `src/app.rs` registers it: `ticks.every(1.seconds(), sdk_payloads::watch)`, named
  `watch-sdk-payloads`, `when(|host| host.is_server())`, `immediately()`.

Reading the ids is one query per process per second while anyone streams, instead of one
per stream. Tests don't run ticks on a timer; they call `app.tick("watch-sdk-payloads")`.

### 3. The stream

`src/http/handlers/sdk_streams.rs`:

```rust
pub async fn show(connection: SdkConnection) -> EventStream {
    let closes = laravel::now().plus(1.hours()).timestamp();

    EventStream::channel(async move |sender| {
        let mut version = sdk_payloads::version().await?;
        let mut etag = current_etag(&connection, version).await?;
        sender.send(payload_event(&etag)).await?;

        let mut changes = laravel::resolve::<PayloadWatch>().await?.subscribe();
        while changes.changed().await.is_ok() {
            let snapshot = changes.borrow_and_update().clone();
            if !snapshot.connections.contains(&connection.id) {
                break;
            }
            if snapshot.version != version {
                version = snapshot.version;
                let latest = current_etag(&connection, version).await?;
                if latest != etag {
                    etag = latest;
                    sender.send(payload_event(&etag)).await?;
                }
            }
            if closes <= laravel::now().timestamp() {
                break;
            }
        }

        Ok(())
    })
    .keep_alive(25.seconds())
    .without_end_event()
}
```

- The route binding answers an unknown key with a 404 before the stream starts.
- The stream subscribes after its first event, so once `streams()` counts it, its first
  ETag is already built. A change after that point always moves the version past the one
  it recorded.
- Version first, then age: when two snapshots arrive before the stream reads one, it still
  sends the last change before it closes.
- `without_end_event`: the framework's `</stream>` event would be an `update` the SDK
  ignores anyway, and a plain end lets `EventSource` reconnect on its own.
- `src/routes/api.rs` registers it outside the `CacheHeaders` middleware:
  `route.get("/sdk/{sdk_connection:client_key}/stream", sdk_streams::show)`. The `api/*`
  CORS paths already cover it.

### 4. The connection page

- `sdk_connections::show` also passes `stream_endpoint`, from
  `route!(sdk_streams::show, connection.client_key.as_str())`.
- `SdkConnections/Show.tsx`: the "Endpoint" term becomes "Payload URL", and "Stream URL"
  follows it, both with Copy, as on the design page.

### 5. Tests

`tests/sdk_streams.rs`. Each test opens the stream with `tokio::join!` beside a script
that waits until `PayloadWatch::streams()` is 1, acts, and then ends the stream, by
travelling two hours and ticking, so the test client can read the whole body.

| Test                                                | Checks                                                                     |
|-----------------------------------------------------|----------------------------------------------------------------------------|
| A stream opens on the payload's ETag                | One `payload` event, its ETag equal to the payload route's `etag` header; `text/event-stream` |
| An unknown key is not found                         | `GET /api/sdk/sdk-nope/stream` is a 404                                    |
| A stream ends an hour after it opens                | Travelling 59 minutes and ticking keeps it open; 61 minutes ends it        |
| Deleting the connection ends its stream             | Delete, tick: the body ends after the first event                         |
| A change in the stream's environment sends an ETag  | Turning the flag on in production sends a second event, equal to the new `etag` header |
| A change in another environment sends nothing       | A staging change bumps the version and sends no event                      |
| A tick without a change sends nothing               | Three ticks, one event                                                     |
| A scoped stream ignores other projects' flags       | A flag in another project bumps the version and sends no event            |
| Idle streams get a keep-alive comment every 25 s    | After 20 s, no comment; after 26 s, one                                    |

`tests/sdk_connections.rs`: the connection page passes `stream_endpoint`.

The two keep-alive tests wait in real time, 20 and 26 seconds, in parallel in one test
binary, so the suite takes about 26 seconds longer.

## Risks

- **The test client and a concurrent script share the test's database transaction.** If
  the stream's queries and the script's writes can't interleave, the tests fall back to
  ending the stream from the script before reading anything else.
- **Two producers per test.** If `EventStream`'s producer can't `resolve` inside a test's
  scope, the handler takes `Inject<PayloadWatch>` and moves it into the closure.
- **A keep-alive comment format.** Axum writes an empty comment, `:` and a blank line, not
  `: keep-alive` as on the design page. The tests count comment lines, whatever their
  text.
