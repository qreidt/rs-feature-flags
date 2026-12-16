# Request: Lay out Test and History

|                  |                                                                                          |
|------------------|------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-271](https://linear.app/cqr/issue/CQR-271/lay-out-test-and-history), team `CQR`, project "rs-feature-flags", milestone "Redesign". Step 9 of 9. Created 2026-12-16. |
| **Branch**       | `feat/test-and-history-layout`, cut from `feat/two-column-review`, CQR-270's hand-off. The PR targets that branch. |
| **User framing** | "I want you to start implementing each one of issues for this item. For each of them: start by creating a cycle with plan.md and tasks.md and commit them, start implementing each task inside the cycle, commit after finishing each of them." |
| **Type**         | Design. No backend change.                                                               |
| **Size**         | Small.                                                                                   |
| **Blocked by**   | [CQR-270](https://linear.app/cqr/issue/CQR-270), in review as PR #69.                    |
| **Refined**      | No question round. The decisions are in [the redesign plan](../../features/admin-ui/redesign.md). |

> This file records the brief **as received**.

## Goal

The flag page's last two tabs match the canvas.

## Decisions

- Test has the attributes on the left and each environment's value and reason on the right.
  Evaluating keeps what was typed.
- History lists each revision with its status, comment, changes and people. The draft has
  Review. Past published revisions have Restore, disabled while a draft is open.
- Each revision's number still opens its own page. The canvas doesn't link it, and the
  comparison would have no other way in.
- Recent changes sits beside the list and links to the audit log.

## Acceptance criteria

- [ ] Fields and JSON both work, with and without a schema
- [ ] Restore opens the new draft's review
- [ ] Discarded revisions can be opened but not restored
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark, as a viewer, an
      editor and an admin
- [ ] All seven gates pass
- [ ] The specs are updated to as-built
