# Tasks: Tell every open stream about a publish within 5 seconds

See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `fix/tell-every-stream-in-time`, cut from `fix/keep-evaluations-from-killing-the-app`. One
commit per task, with its checkbox update in the same commit.

- [x] **1. Guard the one build per publish**
  - Count one instance's reads of the flags in the test with 200 streams.
  - Done when: it passes 10 times out of 10, and fails when each stream builds its own payload.
  - Commit: `test(CQR-281): hold streams to one build per publish`.
  - Result, 2026-12-24: it passed 10 times out of 10. With the sharing taken out of `Payloads`, one
    instance built the payload 100 times for its 100 streams, and the test failed.
- [ ] **2. Run the load tests**
  - The three runs in the plan, with the results in the issue.
  - Done when: both criteria pass, or the issue says what still limits them.
  - Commit: `docs(CQR-281): record the load tests`.
- [ ] **3. Update `.specs/` to as-built (mandatory)**
  - The pages in the plan, for the whole set.
  - Commit: `docs(CQR-281): record the as-built state of the whole set`.
- [ ] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `fix/keep-evaluations-from-killing-the-app`.
  - Move CQR-281 to In Review and link the PR.
  - Commit: `docs(CQR-281): hand off the cycle`.
