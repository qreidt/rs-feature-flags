# Request: Lock the flag before a discard

|                  |                                                                                          |
|------------------|------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-274](https://linear.app/cqr/issue/CQR-274/stop-a-discarded-draft-from-going-live), team `CQR`, project "rs-feature-flags", part of CQR-272. |
| **Branch**       | `fix/lock-the-flag-before-a-discard`, cut from `main` at `00bc249`. The PR targets `main`. |
| **User framing** | "Based on the following tickets, I want you to tackle one at a time. Start by starting a cycle with a plan and tasks md files. Commit them, and then implement one task a time. Remember to commit after finishing each task. Open the PR when done and go to the next. If a PR depends on another issue, aim that PR towards the other branch." |
| **Type**         | Bug fix. One handler.                                                                    |
| **Size**         | Small.                                                                                   |
| **Blocked by**   | Nothing.                                                                                 |
| **Blocks**       | Nothing.                                                                                 |
| **Refined**      | No question round. The message came without its list of tickets, so the set is the project's open issues, CQR-273 to CQR-283. |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

A draft that someone discards never goes live. When one person discards a draft while another
publishes it, only the first of the two succeeds.

What happens today:

1. A discard is saving when a publish of the same draft starts.
2. The publish still reads the revision as a draft, then waits for the row.
3. The discard commits.
4. The publish sets the discarded revision to published, and apps get the draft that was thrown
   away.

## Decisions (from the ticket)

1. Lock the flag at the start of the discard's transaction, as a publish does. One then waits for
   the other.

## Acceptance criteria

- [ ] `a_discard_right_before_a_publish_wins` in `tests/concurrency.rs` passes without its
      `#[ignore]` line
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
