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

- [x] **2. Send a new ETag after a change**
  - Write the tests for a change in the stream's environment, in another environment, a
    tick with no change, a scoped stream, and the two keep-alive windows, and see the ones
    that need the version check fail.
  - Add the version check and the 25-second keep-alive, per approach 3.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-259): send a new etag after a change`.
  - Result, 2026-12-11: seven tests. Four failed first: a production change sent no
    second event, a scoped stream sent one event instead of two, a change at 59 minutes
    never arrived, and a stream idle for 20 seconds already had the framework's
    15-second comment. Three passed at once and guard the check: a staging change, which
    the test asserts moves the shared version, three ticks with no change, and a
    comment at 26 seconds. Then all passed with the version check and
    `keep_alive(25.seconds())`, per approach 3: the second ETag equals the payload's new
    `etag` header, and a flag in another project moves the version but sends nothing.
    Three runs of the file, no flake; the file takes 26 seconds, its two keep-alive
    tests in parallel. `cargo test` passes 465, 11 in the file; `clippy` and
    `fmt --check` are clean.

- [x] **3. Show the stream URL on the connection page**
  - Write the `stream_endpoint` test in `tests/sdk_connections.rs` and see it fail.
  - Pass `stream_endpoint` and show "Payload URL" and "Stream URL", per approach 4.
  - Check in the built-in browser at 375 px and 1280 px, light and dark: both URLs, each
    Copy, and a `curl -N` of the stream URL printing its first event.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-259): show the stream url on the connection page`.
  - Result, 2026-12-11: the test failed first, with no `stream_endpoint` prop, then
    passed. Built per approach 4. As-built: the Stream URL carries one line, "Sends the
    payload's ETag on connect, and a new one each time it changes." Browser check as
    the seeded admin on "Example web app": Payload URL and Stream URL with Copy at
    1280 px light and 375 px dark, both URLs wrapping inside the column, no horizontal
    overflow, Copy changing its label, no console errors. `curl -N` of the stream URL
    against the dev server printed `200`, `text/event-stream`,
    `access-control-allow-origin: *` and one `payload` event whose ETag,
    `"b166eb23b0c339f2d89d500ea198c34f"`, matched the payload response's `etag`.
    Gates: `cargo test` 466 (1 new), `clippy`, `fmt`, `types:check`, `check` clean,
    `npm test` 713 (317 in the repo), build ok.

- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `features/admin-ui/README.md` and `.cycles/README.md`.
  - Record feature 10 as merged, PRs #54 to #57, in the roadmap and the README's status.
  - Commit: `docs(CQR-259): record the as-built payload stream`.
  - Result, 2026-12-11: `architecture.md` names the watcher in the layout, counts four
    API routes, adds the Stream URL to the connection page's notes, has a CQR-259 block
    after CQR-252's in Evaluation, and the 12 tests in the `cargo test` row, 466 in
    all. `product.md` describes the stream under feature 11. `roadmap.md` marks feature
    10 done, #54 to #57, in the summary, the milestone row and its table, and adds a
    feature 11 table with CQR-259 implemented. `.specs/README.md` marks feature 10
    done, adds feature 11 in progress and the Live Updates spec to its sources, and
    moves the build status to this branch. `features/admin-ui/README.md` has the two
    URL rows and the ticket row. `.cycles/README.md` notes feature 10's merge and adds
    this cycle.

- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-259 to In Review and link the PR.
  - Commit: `docs(CQR-259): hand off the cycle`.
  - Result, 2026-12-11: pushed `feat/stream-payload-changes` and opened
    [#58](https://github.com/qreidt/rs-feature-flags/pull/58) against `main`. CQR-259 is
    In Review with the PR linked. CQR-260 branches from here.
