# Request: Add and edit rules in a dialog

|                  |                                                                                          |
|------------------|------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-269](https://linear.app/cqr/issue/CQR-269/add-and-edit-rules-in-a-dialog), team `CQR`, project "rs-feature-flags", milestone "Redesign". Step 7 of 9. Created 2026-12-16. |
| **Branch**       | `feat/rule-dialog`, cut from `feat/default-value-on-the-flag-page`, CQR-268's hand-off. The PR targets that branch. |
| **User framing** | "I want you to start implementing each one of issues for this item. For each of them: start by creating a cycle with plan.md and tasks.md and commit them, start implementing each task inside the cycle, commit after finishing each of them." |
| **Type**         | Design. Two GET routes are removed.                                                      |
| **Size**         | Medium.                                                                                  |
| **Blocked by**   | [CQR-268](https://linear.app/cqr/issue/CQR-268), in review as PR #67.                    |
| **Refined**      | No question round. The decisions are in [the redesign plan](../../features/admin-ui/redesign.md). |

> This file records the brief **as received**.

## Goal

Rules change without leaving the flag page.

## Decisions

- `TargetingRuleForm` moves into a dialog, in the canvas's order: Description, Conditions,
  Serve, Rollout. The rollout has a slider and a number that stay in step.
- The dialog says where the change goes: draft revision 7, or a new draft if none is open.
- A validation error keeps the dialog open with what was typed. Saving closes it.
- Delete rule is in the dialog's footer with no second question. It only changes the draft,
  and discarding the draft brings the rule back.
- The flag page gets every saved group, as the rule pages do today, for the group select. If
  groups grow large, the prop can load when the dialog opens.
- `Flags/Rules/Create`, `Flags/Rules/Edit` and their two GET routes are deleted. Saved links
  to them will return a 404.
- Check the kit's selects and comboboxes inside the dialog on a phone, with twenty
  conditions, before the old pages go.

## Acceptance criteria

- [ ] Adding, editing and deleting a rule works with and without a draft open
- [ ] A server error shows beside its field, with nothing typed lost
- [ ] Every operator and attribute type from CQR-257 still works
- [ ] Escape and Cancel close the dialog, and focus returns to the button that opened it
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark, as a viewer, an
      editor and an admin
- [ ] All seven gates pass
- [ ] The specs are updated to as-built
