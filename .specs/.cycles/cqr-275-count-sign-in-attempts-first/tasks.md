# Tasks: Count sign-in attempts before checking the password

See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `fix/count-sign-in-attempts-first`, cut from `main`. One commit per task, with its checkbox
update in the same commit.

- [ ] **1. Throttle the sign-in with the framework's own limit**
  - Drop the `#[ignore]` line of `guesses_at_once_stay_within_the_sign_in_limit`, and see it fail.
  - Call `.throttle(Limit::per_minute(5))` in `session::store`, drop the hand-written count, and
    give the two tests in `tests/auth.rs` the new message.
  - Done when: the test passes 10 runs in a row, and `cargo test`, `clippy` and `fmt` pass.
  - Commit: `fix(CQR-275): count a sign-in attempt before checking its password`.
- [ ] **2. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`: the throttle in the sign-in section. The shared lines wait for CQR-281, per
    the plan.
  - Commit: `docs(CQR-275): record the as-built sign-in limit`.
- [ ] **3. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-275 to In Review and link the PR.
  - Commit: `docs(CQR-275): hand off the cycle`.
