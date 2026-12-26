# Plan: Compress the SDK payload, and serve it from memory

CQR-284 and CQR-285. Planned 2026-12-25. The brief is in [`request.md`](./request.md).

**Size:** large.

"Server" below means one running copy of the app.

## What changes

| | Today | After |
|---|---|---|
| A payload of 1,000 flags, for a client that accepts gzip | 597 KB | 43 KB |
| A read | One query for the client key, one Redis call for the version | Neither |
| A read while a new payload is being built | Waits for it | Gets the old one |
| A publish reaches apps | On their next read | Within about a second |
| A deleted client key stops working | At once | At once on the server that deleted it, within about a second on the others |
| A listening app's download after a change | One query, one Redis call | One Redis call |
| An evaluation | One query for its secret key, one Redis call | One query for its secret key |
| Reads while PostgreSQL is stopped for 10 seconds | Wait up to 11 seconds | Answered from memory |

## Answers to the open points

The review on 2026-12-25 confirmed point d, which changes what CQR-230 decided, and left the others as
they are.

| | Answer | Why |
|---|---|---|
| **d.** About a second, for changes and for deleted keys | Yes. Up to 30 seconds is fine in real life, and the tests hold it to 5 | A read that doesn't ask Redis can't know of a change before its server's next check. That stays at once a second, since it costs so little. The rest is room for slow builds. |
| **a.** Saved groups on their own URL | A ticket of its own | It's the largest change, and the only one that needs a new SDK. After gzip, a group of 10,000 IDs is 23 KB of the 43, or 204 KB of 224 when the IDs are UUIDs. |
| **b.** Whether an app uses the SDK already | I assume one does | So nothing here breaks SDK 0.1.0 to 0.3.0. |
| **c.** Group IDs in browsers | Goes with a | It decides what that URL serves. |
| **e.** A message to the other servers | No | Messages can get lost, so the check once a second has to exist anyway. It's enough alone. |
| **f.** Whether a publish waits for the build | It doesn't build at all | The next check does. The reasons are under "Reads from memory". |
| **g.** How long a payload stays | An hour in memory, as now, and a minute in Redis | The reasons are under "Payloads in Redis". |

## Where this differs from the tickets

- A publish only raises the version, as it does now. Each server's check builds and stores the
  payload (CQR-285, steps 3 and 4).
- There's no Lua script. Each version has its own key in Redis, so an old payload can't replace a
  newer one.
- The client doesn't name the ETag it expects. The SDK already sends a header that tells the server
  enough.
- Evaluations still look up their secret key in PostgreSQL, so a revoked key stops at once, as now.
  They also still need PostgreSQL to be up.
- Of the five fields in CQR-284's part 2, only the two that today's SDKs can miss leave the JSON.

## Compression (CQR-284)

`Payloads` writes the JSON, hashes it and compresses it once per build, and keeps both copies. That
runs on a blocking thread, so it doesn't hold up requests. `flate2` does the gzip, with its default
backend in plain Rust.

`sdk_payloads::show` sends the gzip copy when `Accept-Encoding` names `gzip` or `*` without `q=0`,
and the plain one otherwise. Both, and the 304, carry the same weak ETag, `W/"…"`, and
`Vary: Accept-Encoding`. CORS adds its own names to `Vary` after the handler. `If-None-Match` matches
with or without the `W/`. The stream's event has the same text as the header.

## What leaves the JSON (CQR-284)

`"rollout": null`, and the default value of an off flag. Every SDK since 0.1.0 reads a missing rollout
as none, and stops at an off flag before it reads the default.

This is worth little. On the load test's flags it takes the plain JSON from 597 KB to 561 KB, and the
gzip copy stays at 43 KB. It helps clients without gzip, and an app no longer sees the value of a flag
that's off. The review kept it.

The other three, `key`, `enabled: true` and empty lists, stay. Today's SDKs read a flag without them
wrong, so they'd need a second format, built, compressed and kept beside the first, to save 3 KB.

An off flag's `default_value` becomes `None` in Rust and optional in the SDK's type. That's SDK 0.3.1,
which behaves the same.

## Reads from memory (CQR-285)

The `watch-sdk-payloads` tick already reads the version once a second, but only while a stream is
open. Now it always runs, first when the server starts, and does the work that reads do today:

1. Ask Redis for the version.
2. Read the SDK connections, and which environments and projects the API keys read. Two small queries.
3. Bring the payload of each environment and project in use up to that version. Take it from Redis if
   another server has stored it. Otherwise build it and store it. Drop payloads nobody uses any more.
4. Wake the streams, which compare ETags as they do now.

A read finds its client key in the list from step 2 and sends the payload from step 3. While a new
payload is being built, or after a build failed, the old one goes out.

Sometimes a server has nothing to answer with yet, in its first moments or for a connection made
within the last second. Then the read does what every read does today. It looks up its key, takes the
payload from Redis or builds it, and shares that build with the other reads waiting for it. An unknown
key costs one query before its 404.

Deleting a connection also takes its key out of that server's list. With one server, a deleted key
still stops at once.

The ticket has the publish build and store the payloads. I'd leave that to the tick for three reasons:

- There's one path for every kind of change, and `bump()` stays as it is.
- Several events within a second end in one build.
- If a server stops right after it raises the version, nothing is left undone. Every other server
  finds the version and builds for itself.

The price is that the server that published takes up to a second to show the change too. Behind a load
balancer the others take that second anyway.

## A refresh after a stream's event

An app can hear of a change from one server and download from another that hasn't caught up. The SDK
asks once per event, so it would keep the old flags.

The SDK already says when it wants the newest flags. It refreshes with `cache: 'no-cache'`, and the
Fetch standard turns that into `Cache-Control: max-age=0`. I checked it with Chrome and with Node 22.
So a request with `max-age=0` or `no-cache` asks Redis for the version before it's answered, as every
read does now. Apps on SDK 0.3.0, the first that listens, need no update.

The ticket suggests that the client names the ETag it expects. That would save the Redis call when the
server is up to date already, but only for apps that update their SDK. The others would stay exposed.
After a publish, 5,000 listening apps cost Redis 5,000 calls, what one second of the load test costs it
today.

## Payloads in Redis

A finished payload goes under `sdk:payload:{version}:{environment}:{project}` for a minute, compressed
and then written as base64, since the cache holds JSON. The cache's own `put` and `get` do it, so the
tests that keep the cache in memory run the same code. An entry that can't be read counts as missing.

A release that changes the JSON has to rename that key. Otherwise a new server could take what an old
one stored. A comment next to the key will say so.

A minute covers every server's next check. Longer would fill Redis during a run of publishes. At one a
second, the load test's three payloads take about 10 MB, or 54 MB with 10,000 UUIDs in the group.

In memory a payload is still rebuilt after an hour, but by the tick, so no read waits for it. That
finds a change whose server stopped before it raised the version. The server that finds one raises the
version, so the others rebuild too.

## When PostgreSQL or Redis is down

- **PostgreSQL.** The tick keeps the list and the payloads it has. Its queries have a time limit, so a
  silent database can't stop it from checking Redis, and it reports an outage once. A server that
  starts during the outage has no keys and can't answer, as today.
- **Redis.** This stays as CQR-283 built it. The first call to fail marks the cache as down, publishes
  still succeed, and the tick raises the version once Redis is back.
- **Request counts.** `flush-reader-usage` takes the counts out of memory before it writes them, so a
  failed write loses them. Reads now go on during an outage, so that starts to matter. The flush
  becomes one transaction, and the counts go back when it fails.

## Tests

- `tests/sdk_payloads.rs`: the gzip body unpacks to the plain one, and `gzip;q=0` gets plain JSON. One
  weak ETag for both, and a 304 with or without `W/`. A read from memory runs no query and no cache
  call. The old payload goes out while a build is held up and after one fails.
- `tests/concurrency.rs`, on two servers: a refresh gets the new payload from the server that hasn't
  checked yet. The second server takes the payload from Redis instead of building it. Two publishes at
  once end on the newer payload on both. A change nobody announced reaches both within the hour.
- `tests/api_evaluations.rs` and `tests/sdk_streams.rs`: the same payload from memory.
- `sdk/src/`: `evaluation-cases.json`, and the payload fixture without the two fields.

Tests that write and then read expect the change at once. They'll run the tick in between. Most go
through one helper in `tests/sdk_payloads.rs`, so few of them change.

## Load tests

The numbers from before exist. The large run of 2026-12-25 used the app code this branch starts from
(`target/load/2026-12-25T04-21-09-607Z`).

| Scenario | Before |
|---|---|
| `payloads`, 5,000 reads a second | 2.4 Gbit/s, p95 1.0 ms. App 1.30 CPU and 82 MiB, PostgreSQL 0.36 CPU, Redis 0.19 CPU |
| `publish-storm` | 20.6 Gbit/s, p95 388 ms. Over five runs, 46 to 59 of 59 publishes went live. App 1.61 CPU and 290 MiB, PostgreSQL 0.38 CPU, Redis 0.11 CPU |
| `breaking-point` | 8,000 reads and 2,880 evaluations a second |
| `streams` | The last of 5,000 told after 0.95 s |
| `outage`, 4,000 reads a second | The longest read took 11.2 s, and 1,982 of 136,606 failed |

The scripts change in three ways:

- k6 asks for gzip, and the two payload scenarios print Gbit/s.
- `streams.mjs` learns the new ETags by reading each payload right after a publish. It would get the
  old one now, so it reads two seconds later, with `cache: 'no-cache'`. Each event's arrival is
  recorded as it comes in, so the delays it reports stay right.
- `outage` stops Redis for 10 seconds too, and fails when a read fails or takes over a second while
  either is stopped.

CQR-284 gets a run of its own before CQR-285 starts, so each issue has its own effect.

## Docs

- `architecture.md`: the payload, cache, stream and SDK sections, the `cargo test` row and the known
  gaps. Its stack table still has the SDK at 0.2.0.
- `product.md` says apps get a publish at once. The flag page says "Apps get it on their next
  request.", which becomes "Apps get it within a few seconds."
- `tests/load/README.md`: the outage scenario.
- `.specs/README.md` and `.specs/.cycles/README.md`: this cycle. They also still have #75 to #85 in
  review, and all ten are merged.

## Not in this cycle

- Saved groups on their own URL, and whether browsers get their IDs. I'll file the ticket when the PR
  opens.
- Client keys and payloads for a server that starts while PostgreSQL is down.

## Risks

- **Turning a flag off in an emergency takes up to a second longer.** An app that polls through a
  browser cache already waits up to 30 seconds, the payload's `max-age`.
- **An idle server makes one Redis call and two small queries a second.** Today it makes none until a
  stream opens.
- **Each environment and project in use is one more build in the same check.** The load test has
  three. With dozens a check could take a few seconds, and changes would reach apps that much later.
- **A server can lose Redis while the others keep it.** It then answers a refresh from memory, and that
  app keeps the old flags until the next change or until its stream reconnects, within the hour. That's
  so today too.
- **A CDN may ignore `Cache-Control` on a request.** It would answer a refresh with its own copy for up
  to 30 seconds. That's so today, and this repo sets up no CDN. With one, the client would have to name
  the ETag in the URL.
- **Code that sets `If-None-Match` itself through `fetch` sends `no-cache` too.** Its reads keep
  costing one Redis call each. The SDK doesn't do that.

## As-built deltas

- **The 10-second limit holds for every build**, also for one that a read starts. Without it, a silent
  database would keep those reads waiting.
- **A check builds two payloads at a time.** Building and compressing take CPU, and more at once would
  leave less of it to reads.
- **The hourly rebuild may take another server's copy from Redis.** That copy is at most a minute old,
  so it has the change that nobody announced too.
- **A refresh whose build fails gets an error**, not the old payload. It asked for the newest flags,
  and the SDK keeps those it has.
- **A failed build is reported once** for each environment and project, until one works again. A
  failed flush is still reported every time, so every 10 seconds.
- **The flush writes last-used times before the counts.** Deleting a reader locks its row and then its
  counts, so the other order could deadlock with a delete.
- **A build's future is boxed.** Every open stream kept room for a build it might have to wait for,
  7.5 KB each. It's 0.5 KB now.
