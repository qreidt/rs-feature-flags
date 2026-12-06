# Tasks: Evaluate every flag at POST /api/evaluations

CQR-232. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/evaluate-every-flag-at-post-api-evaluations`, stacked on
`feat/list-create-and-delete-api-keys`. One commit per task, with its checkbox update in
the same commit.

- [ ] **1. Evaluate every flag at POST /api/evaluations**
  - Move CQR-232 to In Progress in Linear when this task starts.
  - Write `tests/api_evaluations.rs` per approach 4 and see it fail.
  - Add the guard, `ApiKey: Authenticatable`, the route and the handler, per
    approaches 1 and 2.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-232): evaluate every flag at POST /api/evaluations`.

- [ ] **2. Show a curl call in the new-key callout**
  - Add `app_url` to `api_keys::index` with its test, `evaluation-curl.ts` with its test,
    and the callout's "Try it:", per approach 3.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-232): show a curl call for a new key`.

- [ ] **3. Check it by hand**
  - Walk through approach 5.
  - Record anything that differs from the plan as an as-built note in `plan.md`.
  - Commit: `docs(CQR-232): record the hand check`.

- [ ] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `features/admin-ui/README.md`, `product.md`, `roadmap.md`,
    `.specs/README.md` and `.cycles/README.md`. Feature 6 is complete.
  - Commit: `docs(CQR-232): record the as-built evaluation API`.

- [ ] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/list-create-and-delete-api-keys`,
    stacked on #30.
  - Move CQR-232 to In Review and link the PR.
  - Commit: `docs(CQR-232): hand off the cycle`.
