# Tasks: Keep one hanging webhook receiver from holding up the others

See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `fix/deliver-ten-webhooks-at-a-time`, cut from `main`. One commit per task, with its checkbox
update in the same commit.

- [x] **1. Run the worker with ten jobs at a time**
  - Say it in `README.md`, use it in `npm run dev`, and make it the load test's default.
  - Done when: `node tests/load/run.mjs --only slow-webhook` passes, and `cargo test`, `clippy`,
    `fmt` and the frontend checks pass.
  - Commit: `fix(CQR-282): deliver ten webhooks at a time`.
  - Result, 2026-12-24: `slow-webhook` passes at the default size. All 60 deliveries to the four
    working receivers arrived, the slowest in 9.65 seconds. One job at a time missed 16 of them and
    took up to 178 seconds. `cargo test` 549 and 7 ignored, `clippy`, `fmt` and the frontend checks
    pass.
- [x] **2. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`: the worker's setting in CQR-262's section. The shared lines wait for CQR-281,
    per the plan.
  - Commit: `docs(CQR-282): record the as-built worker setting`.
  - Result, 2026-12-24: the job's entry in CQR-262's section has the setting and what it changes.
- [x] **3. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-282 to In Review and link the PR.
  - Commit: `docs(CQR-282): hand off the cycle`.
  - Result, 2026-12-24: [#81](https://github.com/qreidt/rs-feature-flags/pull/81), and CQR-282 is In
    Review.
