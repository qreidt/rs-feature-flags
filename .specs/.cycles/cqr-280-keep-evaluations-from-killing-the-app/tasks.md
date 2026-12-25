# Tasks: Keep too many evaluations from killing the app

See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `fix/keep-evaluations-from-killing-the-app`, cut from `fix/keep-the-payload-in-memory`. One
commit per task, with its checkbox update in the same commit.

- [x] **1. Evaluate from the payload in memory**
  - `ServedPayload` keeps its `Payload`, and `evaluations::store` reads it from `Payloads`.
  - Done when: the new test passes, and the 13 others still do.
  - Commit: `feat(CQR-280): evaluate from the payload in memory`.
  - Result, 2026-12-24: 563 tests pass and 6 stay ignored. The new test failed before the change, since
    the answer had a flag that the app hadn't been told about.
- [x] **2. Cap the evaluations that run at once**
  - The semaphore, the middleware before the guard, and the 503.
  - Done when: a request past the limit gets the 503, and one after it goes through.
  - Commit: `feat(CQR-280): refuse evaluations past what the app can run`.
  - Result, 2026-12-24: 565 tests pass and 6 stay ignored. Without the middleware the new test gets a
    200 instead of the 503. The limit is 100 for now, and task 3 measures it.
- [ ] **3. Run the load tests and set the limit**
  - The three runs in the plan, with the numbers in the issue.
  - Done when: no run has a memory kill, and a run past the limit still answers what the app can.
  - Commit: `docs(CQR-280): record the load tests`, with the limit if it changes.
- [ ] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, per the plan.
  - Commit: `docs(CQR-280): record the as-built evaluations`.
- [ ] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `fix/keep-the-payload-in-memory`.
  - Move CQR-280 to In Review and link the PR.
  - Commit: `docs(CQR-280): hand off the cycle`.
