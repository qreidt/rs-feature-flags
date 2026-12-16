# Request: Put every list in a card

|                  |                                                                                          |
|------------------|------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-264](https://linear.app/cqr/issue/CQR-264/put-every-list-in-a-card), team `CQR`, project "rs-feature-flags", milestone "Redesign". Step 2 of 9. Created 2026-12-16. |
| **Branch**       | `feat/lists-in-cards`, cut from `feat/group-sidebar-and-top-bar` at `0e4852e`, CQR-263's hand-off. The PR targets that branch. |
| **User framing** | "I want you to start implementing each one of issues for this item. For each of them: start by creating a cycle with plan.md and tasks.md and commit them, start implementing each task inside the cycle, commit after finishing each of them." |
| **Type**         | Design. Two components and nine pages. No backend change.                                |
| **Size**         | Small.                                                                                   |
| **Blocked by**   | [CQR-263](https://linear.app/cqr/issue/CQR-263), in review as PR #62.                    |
| **Blocks**       | [CQR-265](https://linear.app/cqr/issue/CQR-265), the flag list, which uses both components. |
| **Refined**      | No question round. The decisions are in [the redesign plan](../../features/admin-ui/redesign.md). |

> This file records the brief **as received**.

## Goal

The other list pages match the canvas's Saved groups page.

## Decisions

- `components/page-header.tsx` takes a title, one line on what the page is for, and the
  action. Projects, Saved groups, Attributes, Environments, SDK connections, API keys,
  Webhooks, Users and Audit log use it.
- Each table sits in a `Card`. Columns, empty states, filters and notices don't change.
- The flag list isn't part of this ticket. It changes in step 3.

## Acceptance criteria

- [ ] All nine lists share the header and the card
- [ ] A wide table scrolls inside its card, and the page doesn't scroll sideways
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark, as a viewer, an
      editor and an admin
- [ ] All seven gates pass
- [ ] The specs are updated to as-built
