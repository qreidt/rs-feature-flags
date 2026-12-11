# Request: Port saved groups to the TypeScript SDK

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-254](https://linear.app/cqr/issue/CQR-254/port-saved-groups-to-the-typescript-sdk), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 5 of 5 for feature 9, Saved groups. Created 2026-12-07. |
| **Branch**       | `feat/evaluate-saved-groups-in-the-sdk`, cut from `feat/use-saved-groups-in-rules` at `db42a65`. The PR targets that branch, stacked on #52.     |
| **User framing** | "Start implementing each one of issues for this item. For each of them: create a cycle with plan.md and tasks.md, start implementing each task inside the cycle, commit after finishing each of them, create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. The SDK's evaluator, client and types. No server or page changes.                                                                       |
| **Size**         | Small. The ticket estimates 3 hours.                                                                                                             |
| **Blocked by**   | [CQR-252](https://linear.app/cqr/issue/CQR-252/evaluate-rules-that-use-saved-groups), PR #51, for the fixtures and the payload's `saved_groups`. Stacked on CQR-253, PR #52. |
| **Blocks**       | Nothing. It closes feature 9.                                                                                                                    |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/RxhCj8TiNhG1uKK5QC2d1P |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

Apps on the SDK evaluate group rules exactly as the server does.

## Decisions (from the ticket)

1. `evaluate(flag, attributes, savedGroups = {})` in `sdk/src/evaluate.ts` mirrors the
   server's four group operators. `SavedGroups` and `SavedGroup` types follow the
   payload's shape, in snake_case like the rest.
2. The client passes the payload's `saved_groups` to every evaluation. A payload without
   the key, from an older server, counts as no groups.
3. The SDK's tests run every case of the updated `evaluation-cases.json` and read the
   updated `sdk-payload.json`.
4. The package version moves to 0.2.0.

## Acceptance criteria

- [ ] Every case of `evaluation-cases.json`, old and new, passes in the SDK
- [ ] The client evaluates a group rule from `sdk-payload.json`
- [ ] A payload without `saved_groups` still loads and evaluates
- [ ] All seven gates pass
