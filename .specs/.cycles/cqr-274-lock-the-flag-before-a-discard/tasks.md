# Tasks: Lock the flag before a discard

See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `fix/lock-the-flag-before-a-discard`, cut from `main`. One commit per task, with its
checkbox update in the same commit.

- [ ] **1. Lock the flag at the start of a discard**
  - Drop the `#[ignore]` line of `a_discard_right_before_a_publish_wins` and add
    `an_edit_right_behind_a_discard_opens_the_next_draft`. See both fail.
  - Make `revisions::lock` `pub`, and call it first in `destroy`'s transaction.
  - Done when: both pass 10 runs in a row, and `cargo test`, `clippy` and `fmt` pass.
  - Commit: `fix(CQR-274): lock the flag before discarding its draft`.
- [ ] **2. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`: the discard in CQR-245's section. The shared lines wait for CQR-281, per
    the plan.
  - Commit: `docs(CQR-274): record the as-built discard`.
- [ ] **3. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-274 to In Review and link the PR.
  - Commit: `docs(CQR-274): hand off the cycle`.
