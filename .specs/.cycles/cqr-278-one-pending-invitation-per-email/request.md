# Request: Allow only one pending invitation per email

|                  |                                                                                          |
|------------------|------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-278](https://linear.app/cqr/issue/CQR-278/allow-only-one-pending-invitation-per-email), team `CQR`, project "rs-feature-flags", part of CQR-272. |
| **Branch**       | `fix/one-pending-invitation-per-email`, cut from `main` at `00bc249`. The PR targets `main`. |
| **User framing** | "Based on the following tickets, I want you to tackle one at a time. Start by starting a cycle with a plan and tasks md files. Commit them, and then implement one task a time. Remember to commit after finishing each task. Open the PR when done and go to the next. If a PR depends on another issue, aim that PR towards the other branch." |
| **Type**         | Bug fix. One handler.                                                                    |
| **Size**         | Small.                                                                                   |
| **Blocked by**   | Nothing.                                                                                 |
| **Blocks**       | Nothing.                                                                                 |
| **Refined**      | No question round. The message came without its list of tickets, so the set is the project's open issues, CQR-273 to CQR-283. |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

An email has at most one pending invitation. When two admins invite the same email at the same
moment today, both succeed, and two links work until one of them is used.

## Decisions (from the ticket)

1. Look for a pending invitation and insert the new one in one transaction that first takes
   `pg_advisory_xact_lock(hashtext(email))`.
2. Not a unique index on unaccepted invitations. An expired invitation would then block a new one.

## Acceptance criteria

- [ ] `inviting_one_email_twice_at_once_leaves_one_invitation` in `tests/concurrency.rs` passes
      without its `#[ignore]` line
- [ ] An expired invitation still doesn't block a new one
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
