# Tasks: Evaluate every flag at POST /api/evaluations

CQR-232. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/evaluate-every-flag-at-post-api-evaluations`, stacked on
`feat/list-create-and-delete-api-keys`. One commit per task, with its checkbox update in
the same commit.

- [x] **1. Evaluate every flag at POST /api/evaluations**
  - Move CQR-232 to In Progress in Linear when this task starts.
  - Write `tests/api_evaluations.rs` per approach 4 and see it fail.
  - Add the guard, `ApiKey: Authenticatable`, the route and the handler, per
    approaches 1 and 2.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-232): evaluate every flag at POST /api/evaluations`.
  - Result, 2026-12-06: CQR-232 moved to In Progress. The 9 tests of approach 4 in
    `tests/api_evaluations.rs` compiled and failed first, every one on a 404. The code
    went in as sketched, and no risk happened: `Option<Map<String, Value>>` decodes
    in a `#[laravel::input]`, and an array, a string or a number fails it with a JSON
    422 on `attributes`. `Authenticated<ApiKey>` before `Valid` works with the guard
    on the group. The 401 body is `{"message": "Unauthenticated."}` with or without
    `Accept`. The flag page comparison runs four users through all three seeded
    environments, so it covers the rollout's inside, outside and missing-id cases
    too. `cargo test` passes 228, 9 of them new. `clippy` and `fmt --check` are clean.

- [x] **2. Show a curl call in the new-key callout**
  - Add `app_url` to `api_keys::index` with its test, `evaluation-curl.ts` with its test,
    and the callout's "Try it:", per approach 3.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-232): show a curl call for a new key`.
  - Result, 2026-12-06: as planned. "Try it:" sits on a row with its own Copy, above
    the command in a `pre` that scrolls sideways, like the connection page's snippet.
    The first draft of `evaluation-curl.ts` went through a shell heredoc that dropped
    the line-continuation backslashes, and `types:check` caught it. `tests/api_keys.rs`
    gains the `app_url` test, 18 there and 229 in all, and
    `evaluation-curl.test.ts` adds 3, 159 Vitest tests in all. All seven gates pass.

- [x] **3. Check it by hand**
  - Walk through approach 5.
  - Record anything that differs from the plan as an as-built note in `plan.md`.
  - Commit: `docs(CQR-232): record the hand check`.
  - Result, 2026-12-06, on `http://localhost:8010` as `test@example.com`, with the
    server and Vite run from a shell as in CQR-228. "Hand check" on `development` lands
    on the list with the callout, and "Try it:" shows the four-line command with
    `http://localhost:8010/api/evaluations` and the new secret. That command, run
    unchanged in a shell, answers 200 with
    `{"environment":"development","features":{...}}`: `checkout-redesign` is `false`
    by `default`, and `max-upload-mb`, `pricing-config` and `welcome-message` are
    `null` and `off`, as the seed leaves `development`. A wrong secret and no
    `Authorization` header each get a 401 with `{"message":"Unauthenticated."}`.
    Deleting the key through its dialog brings the empty state back, and the same
    command then gets the 401 too, leaving the database as found. Light and dark read
    well. Nothing differed from the plan.

- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `features/admin-ui/README.md`, `product.md`, `roadmap.md`,
    `.specs/README.md` and `.cycles/README.md`. Feature 6 is complete.
  - Commit: `docs(CQR-232): record the as-built evaluation API`.
  - Result, 2026-12-06: `architecture.md` lists `src/http/guards.rs`, three API routes
    and their JSON errors, an API key note under Auth, the callout's `curl` call under
    the CQR-228 block, a CQR-232 block under Evaluation, 229 Rust and 159 Vitest tests,
    and a known gap for the missing rate limit and "last used" date. `product.md`
    describes the endpoint and counts features 4 to 6 in review. `roadmap.md` calls
    feature 6 implemented and v1 · Core built. `.specs/README.md` moves feature 6 to
    implemented with the build status on this branch. `features/admin-ui/README.md`
    describes "Try it:" and adds the CQR-232 row. `.cycles/README.md` gains the entry.

- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/list-create-and-delete-api-keys`,
    stacked on #30.
  - Move CQR-232 to In Review and link the PR.
  - Commit: `docs(CQR-232): hand off the cycle`.
  - Result, 2026-12-06: PR #31 against `feat/list-create-and-delete-api-keys`, stacked
    on #30. CQR-232 is In Review with the PR linked. `roadmap.md`, `.specs/README.md`
    and `.cycles/README.md` record #31.
