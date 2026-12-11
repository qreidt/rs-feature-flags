# Tasks: Subscribe to changes in the SDK client

CQR-260. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/sdk-subscribe-to-changes`, cut from `feat/stream-payload-changes`. One
commit per task, with its checkbox update in the same commit.

- [x] **1. Refresh the client when the stream sends a new ETag**
  - Move CQR-260 to In Progress in Linear when this task starts.
  - Write the client tests for no stream without `streaming`, the stream opening after
    the first load, a new ETag, the held ETag, an unreadable header, a newer payload, a
    failed refresh and a missing `EventSource`, per approach 6, and the exposed-header
    test in `tests/sdk_payloads.rs`, and see them fail.
  - Build approaches 1 to 3, and expose `etag` in `src/config/cors.rs`.
  - Done when: the client tests, the payload tests, `npm run types:check` and
    `cargo clippy --all-targets` pass.
  - Commit: `feat(CQR-260): refresh the client when the stream sends a new etag`.
  - Result, 2026-12-11: CQR-260 moved to In Progress. 11 tests in a `streaming` block
    of `sdk/src/client.test.ts`, with a fake server and a fake `EventSource`: 9 failed
    first; the no-stream case and the browser type check passed from the start, as
    they should. The exposed-header test in `tests/sdk_payloads.rs` failed against the
    old CORS config. All passed once approaches 1 to 3 were built. As-built:
    `exposed_headers` takes a `HeaderName`, so it is `header::ETAG` from
    `laravel::http`; the stream listener keeps the last good ETag when an event has
    none. Gates so far: payload tests 26, client tests 43, `types:check`, the SDK's
    own `tsc`, `check`, `clippy` and `fmt` clean, `npm test` passing.
- [x] **2. Subscribe to changes and close the client**
  - Write the tests for subscribers on a stream refresh and a manual one, unsubscribe,
    and `close()` with a refresh in flight, and see them fail.
  - Build approach 4: `subscribe`, `close`, the exports, and version 0.3.0.
  - Done when: `npm test` and `npm run types:check` pass.
  - Commit: `feat(CQR-260): subscribe to changes and close the client`.
  - Result, 2026-12-11: four tests failed first, with no `subscribe`: a stream refresh
    calls subscribers once with the new flags, a load or manual refresh only when the
    flags changed, an unsubscribed listener hears nothing, and after `close()` the
    stream is closed, a refresh in flight applies its flags but calls nobody, later
    events fetch nothing, and `load()` opens no new stream. All 47 client tests pass.
    Built per approach 4. As-built: `sync()` resets its flag in a `finally`, so a
    listener that throws doesn't stop later refreshes; the throw still surfaces as an
    unhandled rejection. `index.ts` exports `EventSourceLike` and
    `EventSourceConstructor`; the package is 0.3.0. `npm test`, `types:check`, the
    SDK's own `tsc` and `check` pass.
- [x] **3. Stream in the connection page's snippet**
  - Write the snippet test rows and see them fail.
  - Build approach 5.
  - Check end to end against the dev server with `node --experimental-eventsource`, and
    the connection page in the built-in browser at 375 px and 1280 px, light and dark,
    per "Checks beyond the tests".
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-260): stream in the connection page's snippet`.
  - Result, 2026-12-11: the snippet row failed first, then passed. Built per approach
    5. End to end: the SDK built with its own `tsc`, and a Node script run with
    `node --experimental-eventsource` loaded "Example web app"'s development flags
    with `streaming: true` and logged from a subscriber. As the seeded admin, turning
    `max-upload-mb` on in development and publishing logged `on=true value=25` under
    a second after Publish; publishing it back off logged `on=false value=null` the
    same way. So CQR-259's watcher tick runs in the dev server's process, and the
    flag is off again as seeded. Browser check of the connection page: the paragraph
    and the snippet with `streaming: true` and `subscribe` at 1280 px light and 375 px
    dark, the code scrolling inside its box, no page overflow, no console errors.
    Gates: `cargo test` 467, `clippy`, `fmt`, `types:check`, `check` clean, `npm test`
    333 in the repo, build ok.
- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `features/admin-ui/README.md` and `.cycles/README.md`.
  - Commit: `docs(CQR-260): record the as-built sdk subscription`.
  - Result, 2026-12-11: `architecture.md` has a CQR-260 block after CQR-259's, notes on
    the CQR-233 client block and the API's exposed `etag`, and the counts, 467 and 333.
    `product.md` and `roadmap.md` describe the SDK side of feature 11, with CQR-260
    implemented in its table. `.specs/README.md` adds it to feature 11 and moves the
    build status to this branch. `features/admin-ui/README.md` notes the snippet and
    its ticket row. `.cycles/README.md` adds this cycle.
- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/stream-payload-changes`, stacked on #58.
  - Move CQR-260 to In Review and link the PR.
  - Commit: `docs(CQR-260): hand off the cycle`.
  - Result, 2026-12-11: pushed `feat/sdk-subscribe-to-changes` and opened
    [#59](https://github.com/qreidt/rs-feature-flags/pull/59) against
    `feat/stream-payload-changes`, stacked on #58. CQR-260 is In Review with the PR
    linked. CQR-261 branches from here.
