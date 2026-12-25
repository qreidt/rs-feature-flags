# Request: Keep one hanging webhook receiver from holding up the others

|                  |                                                                                          |
|------------------|------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-282](https://linear.app/cqr/issue/CQR-282/keep-one-hanging-webhook-receiver-from-holding-up-the-others), team `CQR`, project "rs-feature-flags", part of CQR-272. |
| **Branch**       | `fix/deliver-ten-webhooks-at-a-time`, cut from `main` at `00bc249`. The PR targets `main`. |
| **User framing** | "Based on the following tickets, I want you to tackle one at a time. Start by starting a cycle with a plan and tasks md files. Commit them, and then implement one task a time. Remember to commit after finishing each task. Open the PR when done and go to the next. If a PR depends on another issue, aim that PR towards the other branch." |
| **Type**         | Bug fix. How the worker is started, and the docs that say so.                            |
| **Size**         | Small.                                                                                   |
| **Blocked by**   | Nothing.                                                                                 |
| **Blocks**       | Nothing.                                                                                 |
| **Refined**      | No question round. The message came without its list of tickets, so the set is the project's open issues, CQR-273 to CQR-283. |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

A webhook receiver that stops answering doesn't delay the deliveries to the others. In the load
test, deliveries to four working receivers took up to 180 seconds while a fifth hung, and 16 of 60
hadn't arrived after 3 minutes.

## Decisions (from the ticket)

1. Run the worker with `--concurrency=10`. With 1,000 flags every delivery then arrived within 9.5
   seconds.
2. Consider a shorter timeout too, since enough hanging deliveries at once would still block it.

## Acceptance criteria

- [ ] The repo says how to run the worker in production, with its concurrency
- [ ] `node tests/load/run.mjs --only slow-webhook` passes with that setting
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
