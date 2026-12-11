# Request: Use saved groups in the rule form and on the flag page

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-253](https://linear.app/cqr/issue/CQR-253/use-saved-groups-in-the-rule-form-and-on-the-flag-page), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 4 of 5 for feature 9, Saved groups. Created 2026-12-07. |
| **Branch**       | `feat/use-saved-groups-in-rules`, cut from `feat/evaluate-saved-groups` at `02f9c13`. The PR targets that branch, stacked on #51.                |
| **User framing** | "Start implementing each one of issues for this item. For each of them: create a cycle with plan.md and tasks.md, start implementing each task inside the cycle, commit after finishing each of them, create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. The rule form's validation and props, the condition editor, and the flag page's rule sentences.                                         |
| **Size**         | Medium. The ticket estimates 4 hours.                                                                                                            |
| **Blocked by**   | [CQR-252](https://linear.app/cqr/issue/CQR-252/evaluate-rules-that-use-saved-groups), PR #51.                                                    |
| **Blocks**       | Nothing in feature 9. CQR-254 ports evaluation to the SDK on top of it.                                                                          |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/RxhCj8TiNhG1uKK5QC2d1P |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

Editors target a group from a rule instead of retyping its IDs or conditions, and the
flag page reads the rule by the group's name.

## Decisions (from the ticket)

1. The rule form's operator select gains "is in group", "is not in group", "matches
   group" and "doesn't match group". The value field becomes a select of groups of the
   matching kind.
2. Picking an ID group fills the attribute with the group's attribute, which the editor
   can still change. The group operators that match conditions hide the attribute
   field.
3. The server checks that the group exists and is the right kind for the operator.
4. Flag page sentences: "If `id` is in group Beta testers (5 IDs), serve `true`" and "If
   the user matches group Internal staff, serve `true`". The group's name links to its
   page.
5. Rule changes land in the flag's draft, like every rule change since feature 8.
6. `describeCondition` and its Vitest table gain the four operators.

## Acceptance criteria

- [ ] A rule saves with each group operator and a group of the right kind
- [ ] An unknown group, or one of the wrong kind, is a field error
- [ ] The flag page shows group rules as sentences with the group's name and size
- [ ] Test attributes on the draft agrees with the new rule
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark
- [ ] All seven gates pass
