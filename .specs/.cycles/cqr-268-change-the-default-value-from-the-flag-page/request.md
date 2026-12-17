# Request: Change the default value from the flag page

|                  |                                                                                          |
|------------------|------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-268](https://linear.app/cqr/issue/CQR-268/change-the-default-value-from-the-flag-page), team `CQR`, project "rs-feature-flags", milestone "Redesign". Step 6 of 9. Created 2026-12-16. |
| **Branch**       | `feat/default-value-on-the-flag-page`, cut from `feat/rules-as-cards`, CQR-267's hand-off. The PR targets that branch. |
| **User framing** | "I want you to start implementing each one of issues for this item. For each of them: start by creating a cycle with plan.md and tasks.md and commit them, start implementing each task inside the cycle, commit after finishing each of them." |
| **Type**         | Design, with one PUT route.                                                              |
| **Size**         | Small.                                                                                   |
| **Blocked by**   | [CQR-267](https://linear.app/cqr/issue/CQR-267), in review as PR #66.                    |
| **Refined**      | No question round. The decisions are in [the redesign plan](../../features/admin-ui/redesign.md). |

> This file records the brief **as received**.

## Goal

The default value is edited where it's read, on the Overview tab.

## Decisions

- `PUT /flags/{flag}/default-value` (`flags::default_value::update`) checks the value
  against the flag's type and writes it to the draft. An unchanged value opens no draft.
- A boolean's control is a select. The other types show the value with an Edit button that
  opens a small dialog.
- `EditFlag` and `/flags/{flag}/edit` keep the description and the project, which save at
  once. The default value leaves both, so it has one way in.

## Acceptance criteria

- [ ] Each of the four types can be changed, and a value of the wrong type shows an error
- [ ] Viewers get a 403 and see only the value
- [ ] Editing the details never opens a draft
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark, as a viewer, an
      editor and an admin
- [ ] All seven gates pass
- [ ] The specs are updated to as-built
