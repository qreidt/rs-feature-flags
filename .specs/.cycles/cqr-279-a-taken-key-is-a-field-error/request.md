# Request: Show the key error when two people create the same flag at once

|                  |                                                                                          |
|------------------|------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-279](https://linear.app/cqr/issue/CQR-279/show-the-key-error-when-two-people-create-the-same-flag-at-once), team `CQR`, project "rs-feature-flags", part of CQR-272. |
| **Branch**       | `fix/a-taken-key-is-a-field-error`, cut from `main` at `00bc249`. The PR targets `main`. |
| **User framing** | "Based on the following tickets, I want you to tackle one at a time. Start by starting a cycle with a plan and tasks md files. Commit them, and then implement one task a time. Remember to commit after finishing each task. Open the PR when done and go to the next. If a PR depends on another issue, aim that PR towards the other branch." |
| **Type**         | Bug fix. Five handlers and one shared function.                                          |
| **Size**         | Small.                                                                                   |
| **Blocked by**   | Nothing.                                                                                 |
| **Blocks**       | Nothing.                                                                                 |
| **Refined**      | No question round. The message came without its list of tickets, so the set is the project's open issues, CQR-273 to CQR-283. |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

When two people create a flag with the same key at once, one flag is created and the second person
sees "The key has already been taken." Today they get a 500 page.

## Decisions (from the ticket)

1. Turn `db::is_unique_violation(&error)` into the field error.
2. Check projects, environments, saved groups and attributes too, and fix the ones that answer 500.

## Acceptance criteria

- [ ] `creating_one_key_twice_at_once_makes_one_flag` in `tests/concurrency.rs` passes without its
      `#[ignore]` line
- [ ] Projects, environments, saved groups and attributes are checked, and fixed if they answer 500
      too
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
