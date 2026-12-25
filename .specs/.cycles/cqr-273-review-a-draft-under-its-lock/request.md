# Request: Review a draft under its flag's lock

|                  |                                                                                          |
|------------------|------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-273](https://linear.app/cqr/issue/CQR-273/stop-an-editors-publish-from-carrying-a-production-change), team `CQR`, project "rs-feature-flags", part of CQR-272. [CQR-276](https://linear.app/cqr/issue/CQR-276/record-every-change-that-a-publish-makes-live) is folded in, since it asks for one pull request with this one. |
| **Branch**       | `fix/review-a-draft-under-its-lock`, cut from `main` at `00bc249`. The PR targets `main`. |
| **User framing** | "Based on the following tickets, I want you to tackle one at a time. Start by starting a cycle with a plan and tasks md files. Commit them, and then implement one task a time. Remember to commit after finishing each task. Open the PR when done and go to the next. If a PR depends on another issue, aim that PR towards the other branch." |
| **Type**         | Bug fix. One handler.                                                                    |
| **Size**         | Small.                                                                                   |
| **Blocked by**   | Nothing.                                                                                 |
| **Blocks**       | Nothing.                                                                                 |
| **Refined**      | No question round. The message came without its list of tickets, so the set is the project's open issues, CQR-273 to CQR-283. |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

A publish puts live exactly what it reviewed. An editor's publish can't carry a production
change, and the audit log and the webhooks name every change that goes live.

What happens today:

1. A draft has a `staging` change.
2. An editor publishes it. The app reviews the draft and allows it.
3. Before the publish gets the flag's lock, someone switches `production` on in the same draft.
4. The editor's publish puts both changes live. The audit log mentions only `staging`, and so
   should the webhooks. An admin's publish leaves the same gap in both.

## Decisions (from the tickets)

1. Open the transaction first and lock the flag. Then read the revision again, review it,
   authorize and publish.
2. Both issues go in one pull request, since the same fix covers them.
3. No test covers the webhooks' side, so this adds one.

## Acceptance criteria

- [ ] `an_editors_publish_never_carries_a_production_change` in `tests/concurrency.rs` passes
      without its `#[ignore]` line (CQR-273)
- [ ] `a_publish_records_every_change_it_makes_live` passes without its `#[ignore]` line (CQR-276)
- [ ] A test checks that the webhook body has the late change too (CQR-276)
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
