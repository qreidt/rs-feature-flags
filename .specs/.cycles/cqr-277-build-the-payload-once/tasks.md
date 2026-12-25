# Tasks: Build the payload once after a publish

See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `fix/build-the-payload-once`, cut from `main`. One commit per task, with its checkbox update
in the same commit.

- [ ] **1. Share one build between the requests waiting for it**
  - Drop the `#[ignore]` line of `readers_arriving_after_a_publish_share_one_build`, add the two new
    tests, and see them fail.
  - Add `PayloadBuilds` and join it in `payload`.
  - Done when: the three pass 10 runs in a row, and `cargo test`, `clippy` and `fmt` pass.
  - Commit: `fix(CQR-277): build the payload once for the requests waiting for it`.
- [ ] **2. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`: the shared build in CQR-230's section. The shared lines wait for CQR-281, per
    the plan.
  - Commit: `docs(CQR-277): record the as-built payload build`.
- [ ] **3. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-277 to In Review and link the PR.
  - Commit: `docs(CQR-277): hand off the cycle`.
