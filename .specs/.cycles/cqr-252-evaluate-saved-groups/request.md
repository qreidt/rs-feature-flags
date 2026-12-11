# Request: Evaluate rules that use saved groups

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-252](https://linear.app/cqr/issue/CQR-252/evaluate-rules-that-use-saved-groups), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 3 of 5 for feature 9, Saved groups. Created 2026-12-07. |
| **Branch**       | `feat/evaluate-saved-groups`, cut from `feat/manage-saved-groups` at `050cf72`. The PR targets that branch, stacked on #50.                      |
| **User framing** | "Start implementing each one of issues for this item. For each of them: create a cycle with plan.md and tasks.md, start implementing each task inside the cycle, commit after finishing each of them, create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. The evaluator, the payload and the two evaluation endpoints. No page changes.                                                           |
| **Size**         | Medium. The ticket estimates 5 hours.                                                                                                            |
| **Blocked by**   | [CQR-251](https://linear.app/cqr/issue/CQR-251/list-create-edit-and-delete-saved-groups-at-saved-groups), PR #50.                               |
| **Blocks**       | [CQR-253](https://linear.app/cqr/issue/CQR-253/use-saved-groups-in-the-rule-form-and-on-the-flag-page), and feature 11's CQR-259.               |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/RxhCj8TiNhG1uKK5QC2d1P |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

The server's `evaluate` understands four new operators, and payloads carry the groups
their rules need.

## Decisions (from the ticket)

1. `Operator` gains `in_group` and `not_in_group` for ID lists: the condition's
   attribute text is, or isn't, among the group's IDs. And `matches_group` and
   `not_matches_group` for condition groups: every one of the group's conditions
   matches, or not. Each takes one value, the group's key. `matches_group` ignores the
   condition's attribute.
2. `evaluate(&FlagDefinition, &attributes, &SavedGroups)`, where `SavedGroups` maps keys
   to an ID set or a condition list.
3. An unknown group key fails the condition, `not_` operators included, as a missing
   attribute does. A missing attribute fails `in_group` and `not_in_group` alike, the
   same rule v1 uses for `not_in`.
4. `Payload` gains `saved_groups`: only the groups the payload's live rules use, each ID
   list sorted. `POST /api/evaluations` and Test attributes load the same groups for
   their flags.
5. Saving or deleting a group bumps the SDK payload version.
6. `tests/fixtures/evaluation-cases.json` gains cases for each operator, an unknown group
   and a missing attribute, with `saved_groups` as a new input that defaults to none.
   `tests/fixtures/sdk-payload.json` gains one group of each kind. Step 5 runs both
   files in the SDK.

From the design page: a group's conditions never use another group, and the payload
sample shows an ID group as `{"ids": [...]}`.

## Acceptance criteria

- [ ] Every old and new case in `evaluation-cases.json` passes
- [ ] A payload carries exactly the groups its live rules use
- [ ] `POST /api/evaluations` and Test attributes give the same answer as the payload
      through `evaluate`
- [ ] Editing a group's IDs changes the next payload and evaluation
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
