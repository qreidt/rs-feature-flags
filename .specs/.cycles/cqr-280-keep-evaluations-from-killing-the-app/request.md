# Request: Keep too many evaluations from killing the app

|                  |                                                                                          |
|------------------|------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-280](https://linear.app/cqr/issue/CQR-280/keep-too-many-evaluations-from-killing-the-app), team `CQR`, project "rs-feature-flags", part of CQR-272. |
| **Branch**       | `fix/keep-evaluations-from-killing-the-app`, cut from `fix/keep-the-payload-in-memory` (CQR-283, PR #82), whose payload this evaluates from. The PR targets that branch. |
| **User framing** | "Based on the following tickets, I want you to tackle one at a time. Start by starting a cycle with a plan and tasks md files. Commit them, and then implement one task a time. Remember to commit after finishing each task. Open the PR when done and go to the next. If a PR depends on another issue, aim that PR towards the other branch." |
| **Type**         | Performance fix. The evaluation handler, the payload service and one middleware.         |
| **Size**         | Small.                                                                                   |
| **Blocked by**   | CQR-283, which keeps the payload in memory.                                              |
| **Blocks**       | Nothing. CQR-281 comes after it only because it updates the shared docs.                 |
| **Refined**      | No question round. The message came without its list of tickets, so the set is the project's open issues, CQR-273 to CQR-283. |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

A peak of evaluations slows or refuses some callers instead of killing the app.

At 500 evaluations a second with 1,000 flags, the app was killed for memory 14 times in a minute and
answered 52 a second. Within the limits it holds 120 to 130 a second. Those limits are a p95 under
250 ms and at most 0.1% failed, with the app at 2 CPUs and 1 GiB, and PostgreSQL at 2 CPUs and 2 GiB.

## Decisions (from the ticket)

1. Evaluate from the payload that `GET /api/sdk/{client_key}` serves.
2. Cap how many evaluations run at once, and answer 503 or 429 past that.

## Acceptance criteria

- [ ] `node tests/load/run.mjs --only evaluations` ends with no memory kills
- [ ] The highest rate that holds, from `--only breaking-point`, is written in the issue before and
      after
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
