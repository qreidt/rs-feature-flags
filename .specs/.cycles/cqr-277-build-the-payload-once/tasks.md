# Tasks: Build the payload once after a publish

See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `fix/build-the-payload-once`, cut from `main`. One commit per task, with its checkbox update
in the same commit.

- [x] **1. Share one build between the requests waiting for it**
  - Drop the `#[ignore]` line of `readers_arriving_after_a_publish_share_one_build`, add the two new
    tests, and see them fail.
  - Add `PayloadBuilds` and join it in `payload`.
  - Done when: the three pass 10 runs in a row, and `cargo test`, `clippy` and `fmt` pass.
  - Commit: `fix(CQR-277): build the payload once for the requests waiting for it`.
  - Result, 2026-12-24: the first test failed with 100 builds for 100 readers, and now counts one. The
    failed build's test had a build for every free connection waiting on the table, and now has one,
    whose error reaches all 20 readers while the table is still locked. The third test passed before
    too, since every reader built its own. It guards the sharing. All pass 10 runs in a row.
    `cargo test` 552 and 6 ignored, `clippy` and `fmt` clean.
- [x] **2. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`: the shared build in CQR-230's section. The shared lines wait for CQR-281, per
    the plan.
  - Commit: `docs(CQR-277): record the as-built payload build`.
  - Result, 2026-12-24: CQR-230's section has the shared build, what a failure does, and that each
    process still builds its own.
- [x] **3. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-277 to In Review and link the PR.
  - Commit: `docs(CQR-277): hand off the cycle`.
  - Result, 2026-12-24: opened [#78](https://github.com/qreidt/rs-feature-flags/pull/78) against
    `main`. CQR-277 is In Review with the PR linked.
