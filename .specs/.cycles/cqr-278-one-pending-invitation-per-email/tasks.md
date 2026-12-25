# Tasks: Allow only one pending invitation per email

See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `fix/one-pending-invitation-per-email`, cut from `main`. One commit per task, with its
checkbox update in the same commit.

- [x] **1. Lock the email while inviting it**
  - Drop the `#[ignore]` line of `inviting_one_email_twice_at_once_leaves_one_invitation`, and see it
    fail.
  - Take the advisory lock at the start of `store`'s transaction, and move the two checks after it.
  - Done when: the test passes 10 runs in a row, and `cargo test`, `clippy` and `fmt` pass.
  - Commit: `fix(CQR-278): lock an email while inviting it`.
  - Result, 2026-12-24: the test failed first with two pending invitations. Now one admin gets the
    link and the other the pending invitation's error, 10 runs in a row. The expired invitation's
    test passes unchanged. `cargo test` 550 and 6 ignored, `clippy` and `fmt` clean.
- [x] **2. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`: the lock in CQR-238's section. The shared lines wait for CQR-281, per the plan.
  - Commit: `docs(CQR-278): record the as-built invitation lock`.
  - Result, 2026-12-24: the `store` entry in CQR-238's section names the lock and where the checks run.
- [x] **3. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-278 to In Review and link the PR.
  - Commit: `docs(CQR-278): hand off the cycle`.
  - Result, 2026-12-24: [#79](https://github.com/qreidt/rs-feature-flags/pull/79), and CQR-278 is In Review.
