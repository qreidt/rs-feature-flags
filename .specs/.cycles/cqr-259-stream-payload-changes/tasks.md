# Tasks: Stream payload changes at GET /api/sdk/{client_key}/stream

CQR-259. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/stream-payload-changes`, cut from `main`. One commit per task, with its
checkbox update in the same commit.

- [x] **1. Open a stream on the payload's ETag**
  - Move CQR-259 to In Progress in Linear when this task starts.
  - Write the tests for the first event, the unknown key, the hour limit and a deleted
    connection, per approach 5, and see them fail.
  - Split `payload` and `etag` out of `sdk_payloads::show`, per approach 1. Add
    `PayloadWatch`, the `watch` tick and its registration, per approach 2, and the
    stream's handler and route without the version check, per approach 3.
  - Done when: the Rust gates pass, and the existing payload tests still do.
  - Commit: `feat(CQR-259): open a stream on the payload's etag`.
  - Result, 2026-12-11: CQR-259 moved to In Progress. Four tests in
    `tests/sdk_streams.rs` failed first, to compile, with no `PayloadWatch`, then
    passed: the first event's ETag equals the payload route's `etag` header and the
    response is `text/event-stream`; an unknown key is a 404; travelling 61 minutes and
    ticking ends the stream without a `</stream>` event; deleting the connection and
    ticking ends it after its first event. Built per approaches 1 to 3, minus the
    version check. Neither planned risk about the test scope happened: the stream's
    producer resolves `PayloadWatch`, and its queries interleave with the script's in
    the test's transaction. As-built: tokio gains its `sync` feature for
    `watch::Sender`. The 59-minute half of the hour test moves to task 2, since only an
    event after it can show the stream stayed open. `cargo test` passes 458, 4 new, and
    the payload tests are unchanged; `clippy` and `fmt --check` are clean.

- [ ] **2. Send a new ETag after a change**
  - Write the tests for a change in the stream's environment, in another environment, a
    tick with no change, a scoped stream, and the two keep-alive windows, and see the ones
    that need the version check fail.
  - Add the version check and the 25-second keep-alive, per approach 3.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-259): send a new etag after a change`.

- [ ] **3. Show the stream URL on the connection page**
  - Write the `stream_endpoint` test in `tests/sdk_connections.rs` and see it fail.
  - Pass `stream_endpoint` and show "Payload URL" and "Stream URL", per approach 4.
  - Check in the built-in browser at 375 px and 1280 px, light and dark: both URLs, each
    Copy, and a `curl -N` of the stream URL printing its first event.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-259): show the stream url on the connection page`.

- [ ] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `features/admin-ui/README.md` and `.cycles/README.md`.
  - Record feature 10 as merged, PRs #54 to #57, in the roadmap and the README's status.
  - Commit: `docs(CQR-259): record the as-built payload stream`.

- [ ] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-259 to In Review and link the PR.
  - Commit: `docs(CQR-259): hand off the cycle`.
