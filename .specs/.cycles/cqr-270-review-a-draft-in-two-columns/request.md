# Request: Review a draft in two columns

|                  |                                                                                          |
|------------------|------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-270](https://linear.app/cqr/issue/CQR-270/review-a-draft-in-two-columns), team `CQR`, project "rs-feature-flags", milestone "Redesign". Step 8 of 9. Created 2026-12-16. |
| **Branch**       | `feat/two-column-review`, cut from `feat/rule-dialog`, CQR-269's hand-off. The PR targets that branch. |
| **User framing** | "I want you to start implementing each one of issues for this item. For each of them: start by creating a cycle with plan.md and tasks.md and commit them, start implementing each task inside the cycle, commit after finishing each of them." |
| **Type**         | Design. The props gain group names and the live revision's publisher.                    |
| **Size**         | Medium.                                                                                  |
| **Blocked by**   | [CQR-269](https://linear.app/cqr/issue/CQR-269), in review as PR #68.                    |
| **Refined**      | No question round. The decisions are in [the redesign plan](../../features/admin-ui/redesign.md). |

> This file records the brief **as received**.

## Goal

The review shows what changes on the left and publishes on the right.

## Decisions

- Changes are grouped by environment, with the default value under "Every environment".
  Unchanged environments share one line.
- Switches, default values and rollouts read as before and after. An edited rule shows Was
  and Now, with the parts that differ in color.
- In a long value list, the review shows added and removed values first and cuts only the
  unchanged ones. This differs from the canvas, which cuts every list to four values and
  could hide the one that changed.
- A rollout shows both percentages on one bar. "Everyone already in the rollout stays in it"
  shows only when the percentage grows and the attribute is the same, because another
  attribute puts users in other buckets.
- Rules name their saved groups, as the flag page does. Today the review shows keys.
- Activity says who opened the draft and who published the live revision. Both come from the
  revisions, so there's no new query on the audit log.
- The Publish panel says which environments the draft reaches. It has the comment, Publish
  and Discard, or the reason Publish is disabled.

## Acceptance criteria

- [ ] All seven kinds of change read correctly
- [ ] A changed value in a long list is always visible
- [ ] An editor sees why they can't publish to production
- [ ] On a phone, the Publish panel comes after the changes
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark, as a viewer, an
      editor and an admin
- [ ] All seven gates pass
- [ ] The specs are updated to as-built
