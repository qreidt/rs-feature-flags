# Request: Stream payload changes at GET /api/sdk/{client_key}/stream

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-259](https://linear.app/cqr/issue/CQR-259/stream-payload-changes-at-get-apisdkclient-keystream), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 1 of 4 for feature 11, Live updates. Created 2026-12-07. |
| **Branch**       | `feat/stream-payload-changes`, cut from `main` at `c235121`, after feature 10 was squash-merged. The PR targets `main`.                          |
| **User framing** | "Start implementing each one of issues for this item. For each of them: create a cycle with plan.md and tasks.md, start implementing each task inside the cycle, commit after finishing each of them, create a PR pointing to the branch from the issue before it. If it's the first issue, just point to main." |
| **Type**         | Feature. A server-sent events route, a per-process watcher, and one line on the connection page.                                                |
| **Size**         | Medium. The ticket estimates 5 hours.                                                                                                            |
| **Blocked by**   | Nothing open. CQR-252, the last change to the payload, is merged.                                                                                |
| **Blocks**       | [CQR-260](https://linear.app/cqr/issue/CQR-260/subscribe-to-changes-in-the-sdk-client).                                                         |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/Waj1swNp7u96QSXPgCmMmX                |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

An app keeps one connection open and hears within seconds that its flags changed, instead
of polling the payload.

## Decisions (from the ticket)

1. `GET /api/sdk/{sdk_connection:client_key}/stream` answers with server-sent events
   through the framework's `EventStream`. No sign-in and open CORS, like the payload
   route.
2. On connect, and then whenever the connection's payload changes, it sends a `payload`
   event whose data is `{"etag": "..."}`, the payload's current ETag. The app then fetches
   the payload, which the cache already serves. The stream never carries the payload
   itself, so there's one way to read it.
3. One watcher per server process reads the payload version once a second and wakes the
   open streams. Each stream rebuilds its own ETag and sends only when it changed, since a
   publish in `staging` bumps the shared version too. The default cache store is the
   database, which can't push, so the watcher polls. Redis pub/sub can replace it later.
4. A comment line every 25 seconds keeps proxies from closing an idle stream. The server
   ends each stream after an hour, and `EventSource` reconnects on its own.
5. An unknown key is a 404 before streaming starts. A connection deleted mid-stream ends
   its stream at the next check.
6. The connection page shows the stream URL under the payload URL.

Files from the ticket: `src/http/handlers/sdk_payloads.rs` or a new
`src/http/handlers/sdk_streams.rs`, `src/listeners/sdk_payloads.rs` (the watcher),
`src/routes/api.rs`, `resources/js/pages/SdkConnections/Show.tsx` and
`tests/sdk_streams.rs`.

## Acceptance criteria

- [ ] A new stream's first event carries the payload's ETag
- [ ] Publishing a change in the connection's environment sends a new event within 2
      seconds, and a change in another environment sends none
- [ ] An unknown key is a 404, and deleting the connection ends its stream
- [ ] Idle streams get a keep-alive comment every 25 seconds
- [ ] All seven gates pass
