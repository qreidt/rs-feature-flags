# Plan: Subscribe to changes in the SDK client

CQR-260. Planned 2026-12-11. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 4 hours. The client gains a stream, a listener set and a closed
state; the API exposes one header; the snippet gains two lines.

## What changes

| Area               | Today                                          | After this cycle                                                              |
|--------------------|------------------------------------------------|-------------------------------------------------------------------------------|
| `ClientOptions`    | `apiHost`, `clientKey`, `fetch`                | Also `streaming` and `EventSource`                                            |
| `Client`           | `load`, `refresh`, `evaluate`, `getValue`, `isOn` | Also `subscribe` and `close`                                               |
| `refresh()`        | The same request as `load()`                   | Asks with `cache: 'no-cache'`, so a browser revalidates past its 30 seconds   |
| API CORS           | No exposed headers                             | `etag` exposed, so a browser on another origin can read it                    |
| Snippet            | `createClient`, `load`, `isOn`                 | Adds `streaming: true` and a `subscribe` call                                 |
| `sdk/package.json` | 0.2.0                                          | 0.3.0                                                                         |

No table, route or payload shape changes. A client without `streaming` makes the same
requests as today, apart from `refresh()`'s cache mode.

## Approach

### 1. What the client holds

`createClient` keeps, beside `payload`:

- `body`: the text of the last payload it applied. A fetch whose text equals it changed
  nothing, so it calls no listener. Text, not the ETag, so a response whose `etag` the
  client can't read still compares.
- `etag`: the last response's `etag` header. When a browser can't read it, the ETag of the
  stream event that asked for the refresh stands in, so the same ETag doesn't refresh
  twice.

`update(init, standIn)` makes the request, reads the text and parses it, then sets
`payload`, `body`, and `etag` to the header or else `standIn`. When the text changed and
the client isn't closed, it calls the listeners. `load()` calls it with no init and no
stand-in, `refresh()` with `{ cache: 'no-cache' }`, and the stream with the event's ETag
as well. A failure rejects and keeps what the client held, as today.

`cache: 'no-cache'` matters once a stream exists: the payload is `public, max-age=30`, so
a browser asked again within 30 seconds of the last load would answer from its own cache
with the old flags. `no-cache` makes it revalidate with `If-None-Match`; the server
answers 304 or the new payload. Node's `fetch` accepts the option.

### 2. Reading the ETag across origins

Apps load flags from another origin. `etag` isn't a CORS-safelisted response header, so a
browser hides it unless the response exposes it. `src/config/cors.rs` sets
`exposed_headers: vec!["etag".to_owned()]`. A test in `tests/sdk_payloads.rs` sends an
`Origin` and checks `access-control-expose-headers`. The stand-in from approach 1 covers a
proxy that drops the header anyway, at the cost of one refresh per connect.

### 3. The stream

```ts
export type EventSourceLike = {
    addEventListener(type: 'payload', listener: (event: { data: string }) => void): void;
    close(): void;
};
export type EventSourceConstructor = new (url: string) => EventSourceLike;
```

The browser's `EventSource` fits this shape, so `EventSource: globalThis.EventSource` type
checks. The option falls back to `globalThis.EventSource`. With `streaming` and neither,
`load()` rejects before fetching: "No EventSource available: pass one to createClient."

After the first `load()` that succeeds, a streaming client that isn't closed and has no
stream opens `new EventSource(`${url}/stream`)` and listens for `payload`. Each event sets
`latest` to its ETag and calls `sync()`:

```ts
async function sync() {
    if (syncing) return;
    syncing = true;
    let asked: string | null = null;
    while (!closed && latest !== null && latest !== etag && latest !== asked) {
        asked = latest;
        try {
            await update({ cache: 'no-cache' }, asked);
        } catch {
            break;
        }
    }
    syncing = false;
}
```

- One refresh at a time. Events that arrive during it update `latest`, and the loop asks
  again only if `latest` moved past what it asked for.
- A refresh that already returned a newer payload stops the loop: its header is the newer
  ETag, and that ETag's own event then matches.
- A failed refresh stops the loop and keeps the last payload. The next event, or the
  connect event after `EventSource` reconnects, tries again.
- Data that isn't JSON with a string `etag` is ignored.

### 4. Subscribe and close

- `subscribe(listener)` adds the listener to a `Set` and returns a function that removes
  it. Listeners get no arguments; they read flags through the client.
- `close()` marks the client closed, closes the stream and clears the listeners. A refresh
  in flight still applies its payload but calls nobody, and `load()` after `close()`
  opens no stream. Checks keep working on the last payload.

`sdk/src/index.ts` exports the new types. `sdk/package.json` goes to 0.3.0.

### 5. Snippet and page

`sdkSnippet` adds `streaming: true,` to the options and, after the check:

```ts
// Called after each published change arrives.
flags.subscribe(() => render());
```

The connection page's paragraph above it adds: "With `streaming`, published changes
arrive on their own. In Node, pass `EventSource` from a package such as `eventsource`."

### 6. Tests

`sdk/src/client.test.ts`, with a fake `EventSource` that records its URL, its listeners
and whether it was closed, and can emit a `payload` event; and a fake server whose
payload and `etag` a test can change.

| Test                                                         | Shows                                   |
|--------------------------------------------------------------|-----------------------------------------|
| No stream without `streaming`                                | AC 4                                    |
| One stream at `{url}/stream` after the first load, not before, and none after a failed first load | decision 2 |
| A new ETag refreshes once with `no-cache` and calls subscribers once, with the new flags | AC 1                   |
| The ETag the client holds triggers nothing                   | AC 2                                    |
| An unreadable header refreshes on the first event only       | approach 2's stand-in                   |
| A refresh that got a newer payload doesn't fetch again       | approach 3                              |
| A failed refresh keeps the flags, and the next event retries | decision 4                              |
| Unsubscribe, and `close()` with a refresh in flight          | AC 3                                    |
| `streaming` with no `EventSource` rejects before fetching; the global one is used when none is given | approach 3 |
| A manual `refresh()` calls subscribers only when the payload changed | decision 3                      |

`resources/js/lib/sdk-snippet.test.ts` checks `streaming: true` and `subscribe` after
`load`. `tests/sdk_payloads.rs` checks the exposed header.

## Checks beyond the tests

- End to end against the dev server: build the SDK, run a Node script with
  `node --experimental-eventsource` that loads a connection's flags and logs from a
  subscriber, then publish a change in the built-in browser and see the log within two
  seconds. This also shows CQR-259's watcher tick running in the server process, which
  its tests drive by hand.
- The connection page's snippet and paragraph at 375 px and 1280 px, light and dark.

## Risks

- **The browser's HTTP cache.** Without `no-cache`, a refresh within 30 seconds of the
  last load reads the cached payload and the change is missed until the next one.
  Covered by approach 1 and its test on the request's init.
- **An unreadable `etag`.** Covered by approach 2, and by the stand-in if a proxy strips
  it.
- **Fake timing.** The fakes answer at once, so a test reads the state after the
  client's promises settle, not after a timer.
