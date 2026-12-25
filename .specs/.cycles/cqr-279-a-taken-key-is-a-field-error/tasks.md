# Tasks: Show the key error when two people create the same flag at once

See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `fix/a-taken-key-is-a-field-error`, cut from `main`. One commit per task, with its checkbox
update in the same commit.

- [x] **1. Answer a key taken meanwhile with the form's error**
  - Drop the `#[ignore]` line of `creating_one_key_twice_at_once_makes_one_flag`, add the test for
    the other four forms, and see both fail.
  - Add `key_taken`, and pass the five inserts through it.
  - Done when: both tests pass 10 runs in a row, and `cargo test`, `clippy` and `fmt` pass.
  - Commit: `fix(CQR-279): answer a key taken meanwhile with the form's error`.
  - Result, 2026-12-24: all five forms answered 303 and 500 first. Now they answer 303 and the key
    error, 10 runs in a row. `cargo test` 551 and 6 ignored, `clippy` and `fmt` clean.
- [x] **2. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`: the function in CQR-206's section. The shared lines wait for CQR-281, per the
    plan.
  - Commit: `docs(CQR-279): record the as-built key error`.
  - Result, 2026-12-24: CQR-206's section names `key_taken` and the five forms that use it.
- [x] **3. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-279 to In Review and link the PR.
  - Commit: `docs(CQR-279): hand off the cycle`.
  - Result, 2026-12-24: [#80](https://github.com/qreidt/rs-feature-flags/pull/80), and CQR-279 is In
    Review.
