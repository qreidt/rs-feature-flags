# Request: Count sign-in attempts before checking the password

|                  |                                                                                          |
|------------------|------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-275](https://linear.app/cqr/issue/CQR-275/count-sign-in-attempts-before-checking-the-password), team `CQR`, project "rs-feature-flags", part of CQR-272. |
| **Branch**       | `fix/count-sign-in-attempts-first`, cut from `main` at `00bc249`. The PR targets `main`. |
| **User framing** | "Based on the following tickets, I want you to tackle one at a time. Start by starting a cycle with a plan and tasks md files. Commit them, and then implement one task a time. Remember to commit after finishing each task. Open the PR when done and go to the next. If a PR depends on another issue, aim that PR towards the other branch." |
| **Type**         | Bug fix. One handler.                                                                    |
| **Size**         | Small.                                                                                   |
| **Blocked by**   | Nothing.                                                                                 |
| **Blocks**       | Nothing.                                                                                 |
| **Refined**      | No question round. The message came without its list of tickets, so the set is the project's open issues, CQR-273 to CQR-283. |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

The limit of 5 sign-in attempts a minute holds when guesses arrive at once. When 50 arrived
together, the app checked all 50 against the password.

## Decisions (from the ticket)

1. Call `.throttle(Limit::per_minute(5))` on the login attempt, which counts before it checks the
   password.
2. That changes the lockout message from "Too many sign-in attempts" to "Too many login attempts".
   Two tests in `tests/auth.rs` then need the new wording, or the app needs a custom message.

## Acceptance criteria

- [ ] `guesses_at_once_stay_within_the_sign_in_limit` in `tests/concurrency.rs` passes without its
      `#[ignore]` line
- [ ] The lockout message still says how long to wait
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
