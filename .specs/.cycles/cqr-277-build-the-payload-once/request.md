# Request: Build the payload once after a publish

|                  |                                                                                          |
|------------------|------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-277](https://linear.app/cqr/issue/CQR-277/build-the-payload-once-after-a-publish), team `CQR`, project "rs-feature-flags", part of CQR-272. |
| **Branch**       | `fix/build-the-payload-once`, cut from `main` at `00bc249`. The PR targets `main`.       |
| **User framing** | "Based on the following tickets, I want you to tackle one at a time. Start by starting a cycle with a plan and tasks md files. Commit them, and then implement one task a time. Remember to commit after finishing each task. Open the PR when done and go to the next. If a PR depends on another issue, aim that PR towards the other branch." |
| **Type**         | Performance fix. One handler.                                                            |
| **Size**         | Small.                                                                                   |
| **Blocked by**   | Nothing.                                                                                 |
| **Blocks**       | CQR-283 in code: it keeps the finished payload in memory, on top of this.                |
| **Refined**      | No question round. The message came without its list of tickets, so the set is the project's open issues, CQR-273 to CQR-283. |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

After a publish, one request builds the payload and the others wait for it. When 100 requests
arrived right after a publish, the app built the same payload 100 times. Each build runs at least
four queries over every flag, so the database works hardest right after each publish.

## Decisions (from the ticket)

1. Let one request build the payload while the others wait, then have them read the result.
2. In-process is enough. With several app processes, that means one build per process.

## Acceptance criteria

- [ ] `readers_arriving_after_a_publish_share_one_build` in `tests/concurrency.rs` passes without
      its `#[ignore]` line
- [ ] A build that fails doesn't leave the other requests waiting
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
