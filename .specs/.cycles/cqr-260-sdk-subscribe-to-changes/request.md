# Request: Subscribe to changes in the SDK client

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-260](https://linear.app/cqr/issue/CQR-260/subscribe-to-changes-in-the-sdk-client), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 2 of 4 for feature 11, Live updates. Created 2026-12-07. |
| **Branch**       | `feat/sdk-subscribe-to-changes`, cut from `feat/stream-payload-changes` at `b7040ac`, CQR-259's hand-off. The PR targets `feat/stream-payload-changes`. |
| **User framing** | "Start implementing each one of issues for this item. For each of them: create a cycle with plan.md and tasks.md, start implementing each task inside the cycle, commit after finishing each of them, create a PR pointing to the branch from the issue before it. If it's the first issue, just point to main." |
| **Type**         | Feature. Two options and two methods on the TypeScript SDK's client, and the connection page's snippet.                                          |
| **Size**         | Medium. The ticket estimates 4 hours.                                                                                                            |
| **Blocked by**   | [CQR-259](https://linear.app/cqr/issue/CQR-259/stream-payload-changes-at-get-apisdkclient-keystream), in review as PR #58. This branch stacks on it. |
| **Blocks**       | Nothing. CQR-261 and CQR-262, webhooks, stack on this branch only to keep one line of PRs.                                                       |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/Waj1swNp7u96QSXPgCmMmX                |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

An app on the SDK picks up a published change within seconds, without polling, by turning
on one option.

## Decisions (from the ticket)

1. `createClient` takes `streaming: true` and an optional `EventSource` constructor,
   injected the way `fetch` is. Browsers have one. Node 22 doesn't, so Node apps pass one
   from a package such as `eventsource`. The SDK keeps no runtime dependencies.
2. After the first successful `load()`, a streaming client opens
   `GET {apiHost}/api/sdk/{clientKey}/stream`. On a `payload` event whose ETag differs
   from the one it holds, it calls `refresh()`.
3. `subscribe(listener)` calls the listener after each refresh that changed the payload,
   and returns a function that unsubscribes. `close()` closes the stream.
4. If the stream drops, the client keeps its last payload and `EventSource` reconnects.
   Checks never wait on the stream.
5. The connection page's snippet adds `streaming: true` and a `subscribe` call.

Files from the ticket: `sdk/src/client.ts` and `sdk/src/index.ts`,
`sdk/src/client.test.ts`, `resources/js/lib/sdk-snippet.ts` and its test, and
`sdk/package.json` (0.3.0).

## Acceptance criteria

- [ ] With `streaming: true`, a `payload` event with a new ETag triggers one refresh and
      calls subscribers
- [ ] An event with the ETag the client already has triggers nothing
- [ ] `close()` and the unsubscribe function stop all further calls
- [ ] Without `streaming`, the client opens no stream, as before
- [ ] The client's tests use a fake `EventSource`
- [ ] All seven gates pass
