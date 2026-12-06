# Tasks: Serve an environment's flags at GET /api/sdk/{client_key}

CQR-229. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/serve-an-environments-flags-at-get-api-sdk-client-key`, stacked on
`feat/show-rename-and-delete-an-sdk-connection`. One commit per task, with its checkbox
update in the same commit.

- [x] **1. Load an environment's flag definitions**
  - Move CQR-229 to In Progress in Linear when this task starts.
  - Write the fixture and its round-trip test, and see it fail to compile.
  - Add `Payload` and move `definition` into `src/actions/flag_definitions.rs` with
    `for_environment`, per approaches 1 and 2.
  - Done when: the round trip and the `tests/evaluations.rs` tests pass unchanged, and
    `clippy` and `fmt --check` are clean.
  - Commit: `feat(CQR-229): load an environment's flag definitions`.
  - Result, 2026-12-06: CQR-229 moved to In Progress. The round-trip test failed to
    compile first, with no `Payload`. The first risk didn't happen: `.query(..)`
    filters the `has_many` by `environment_id` inside `with`. `definition` moved
    with one change, `row.filter(|row| row.enabled)`, so an off row gives no rules.
    The 10 tests of `tests/evaluations.rs` and the evaluation fixture pass unchanged.
    `vp check` formats the new fixture too. `clippy` and `fmt --check` are clean.

- [x] **2. Serve the payload at `/api/sdk/{client_key}`**
  - Write the endpoint tests of approach 5 and see them fail.
  - Add `sdk_payloads::show` and the route with its `CacheHeaders`, per approach 3.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-229): serve an environment's flags at /api/sdk/{client_key}`.
  - Result, 2026-12-06: six of the seven endpoint tests failed first; the unknown key
    already gave 404 from the API fallback. `{sdk_connection:client_key}` binds by the
    key, `30.seconds()` comes with the prelude, and `CacheHeaders` adds the ETag and
    answers `If-None-Match` with 304. The seeded connection's payload evaluates
    `{"country":"BR"}` to the first rule of `checkout-redesign`. `cargo test` runs 190
    tests. `clippy` and `fmt --check` are clean.

- [x] **3. Show the endpoint on the connection page**
  - Add the `endpoint` prop and its test, then the row, per approach 4.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-229): show the endpoint on the connection page`.
  - Result, 2026-12-06: the third risk happened. The test client's host comes from
    `APP_URL`, `http://localhost:8000`, so the test compares the prop against
    `url::to("/api/sdk/{key}")` instead of a fixed `http://localhost`. The row puts
    the URL in monospace with `break-all`, then `CopyButton`. All seven gates pass:
    191 Rust tests, 81 Vitest tests.

- [x] **4. Check it in the browser**
  - Walk through approach 6.
  - Record anything that differs from the plan as an as-built note in `plan.md`.
  - Commit: `docs(CQR-229): record the browser check`.
  - Result, 2026-12-06: `curl` on the dev server's "Example web app" key got the
    `development` payload: four flags sorted by key, `checkout-redesign` on with its
    three seeded rules (no rollout, 50% by `id`, 10% by `id`), the other three off with
    no rules. Headers: `cache-control: public, max-age=30` and an ETag; sending the ETag
    back as `If-None-Match` got a 304. `sdk-nope` got a 404 with no cache headers. The
    page shows the Endpoint row light and dark, and Copy wrote the full URL (clipboard
    stubbed, as the pane refuses writes). As-built notes 1 to 3 in `plan.md`.

- [x] **5. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `features/admin-ui/README.md`, `product.md`, `roadmap.md`,
    `.specs/README.md` and `.cycles/README.md`.
  - Commit: `docs(CQR-229): record the as-built SDK payload`.
  - Result, 2026-12-06: `architecture.md` gains `src/actions/` in the layout, the open
    API routes, an Evaluation block for CQR-229 and the 191-test count. `product.md`
    describes the endpoint in feature 5 and adds "Payload" to the glossary. The admin
    UI spec, the roadmap (PR #25), the specs README and the cycles index follow.

- [x] **6. Open the PR and update Linear**
  - Push the branch and open a PR against
    `feat/show-rename-and-delete-an-sdk-connection`, stacked on #24.
  - Move CQR-229 to In Review and link the PR.
  - Commit: `docs(CQR-229): hand off the cycle`.
  - Result, 2026-12-06: PR #25 is open against
    `feat/show-rename-and-delete-an-sdk-connection`. CQR-229 is In Review with the PR
    linked.
