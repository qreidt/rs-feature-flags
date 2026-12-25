# Request: Tell every open stream about a publish within 5 seconds

|                  |                                                                                          |
|------------------|------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-281](https://linear.app/cqr/issue/CQR-281/tell-every-open-stream-about-a-publish-within-5-seconds), team `CQR`, project "rs-feature-flags", part of CQR-272. |
| **Branch**       | `fix/tell-every-stream-in-time`, cut from `fix/keep-evaluations-from-killing-the-app` (CQR-280, PR #84). The PR targets that branch, since this cycle also records that one's numbers in the shared docs. |
| **User framing** | "Based on the following tickets, I want you to tackle one at a time. Start by starting a cycle with a plan and tasks md files. Commit them, and then implement one task a time. Remember to commit after finishing each task. Open the PR when done and go to the next. If a PR depends on another issue, aim that PR towards the other branch." |
| **Type**         | Performance fix, most of it done by CQR-283. A test, the load runs and the docs that every cycle of this set changes. |
| **Size**         | Small.                                                                                   |
| **Blocked by**   | CQR-283, which keeps the payload and its ETag in memory.                                 |
| **Blocks**       | Nothing.                                                                                 |
| **Refined**      | No question round. The message came without its list of tickets, so the set is the project's open issues, CQR-273 to CQR-283. |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

Every open stream hears of a publish within 5 seconds, and payload reads leave the app enough CPU to
publish.

With 5,000 streams open and 1,000 flags, 26% heard within 5 seconds, and the last after 16.5. At
1,000 payload reads a second with 300 flags, 1 of 60 publishes went live in a minute. At 5,000 a
second with 1,000 flags, none did.

## Decisions (from the ticket)

1. Work out the finished body and its ETag once per publish, and keep them in each process's memory.
2. Streams only read the ETag.

## Acceptance criteria

- [ ] `node tests/load/run.mjs --only streams` passes at the large size
- [ ] `node tests/load/run.mjs --size medium --only payloads,publish-storm` passes, or the issue says
      what still limits it
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
