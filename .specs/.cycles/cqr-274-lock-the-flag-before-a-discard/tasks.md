# Tasks: Lock the flag before a discard

See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `fix/lock-the-flag-before-a-discard`, cut from `main`. One commit per task, with its
checkbox update in the same commit.

- [x] **1. Lock the flag at the start of a discard**
  - Drop the `#[ignore]` line of `a_discard_right_before_a_publish_wins` and add
    `an_edit_right_behind_a_discard_opens_the_next_draft`. See both fail.
  - Make `revisions::lock` `pub`, and call it first in `destroy`'s transaction.
  - Done when: both pass 10 runs in a row, and `cargo test`, `clippy` and `fmt` pass.
  - Commit: `fix(CQR-274): lock the flag before discarding its draft`.
  - Result, 2026-12-24: `a_discard_right_before_a_publish_wins` failed first with both requests
    saved, [303, 303]. The edit was a real bug too. Without the lock, a rule added while the
    discard was saving answered 303 and went into the discarded draft, and no open draft had it.
    With the lock, the edit waits and opens revision 3 from the live one. All five tests that race
    an edit, a discard or a publish pass 10 runs in a row. `cargo test` 551 and 6 ignored, `clippy`
    and `fmt` clean.
- [x] **2. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`: the discard in CQR-245's section. The shared lines wait for CQR-281, per
    the plan.
  - Commit: `docs(CQR-274): record the as-built discard`.
  - Result, 2026-12-24: the `destroy` entry in CQR-245's section says what the lock does to a publish
    and to an edit that wait for it.
- [x] **3. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-274 to In Review and link the PR.
  - Commit: `docs(CQR-274): hand off the cycle`.
  - Result, 2026-12-24: opened [#76](https://github.com/qreidt/rs-feature-flags/pull/76) against
    `main`. CQR-274 is In Review with the PR linked.
