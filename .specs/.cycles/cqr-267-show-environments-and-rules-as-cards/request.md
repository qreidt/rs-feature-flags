# Request: Show environments and rules as cards

|                  |                                                                                          |
|------------------|------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-267](https://linear.app/cqr/issue/CQR-267/show-environments-and-rules-as-cards), team `CQR`, project "rs-feature-flags", milestone "Redesign". Step 5 of 9. Created 2026-12-16. |
| **Branch**       | `feat/rules-as-cards`, cut from `feat/flag-page-tabs`, CQR-266's hand-off. The PR targets that branch. |
| **User framing** | "I want you to start implementing each one of issues for this item. For each of them: start by creating a cycle with plan.md and tasks.md and commit them, start implementing each task inside the cycle, commit after finishing each of them." |
| **Type**         | Design. No backend change.                                                               |
| **Size**         | Large.                                                                                   |
| **Blocked by**   | [CQR-266](https://linear.app/cqr/issue/CQR-266), in review as PR #65.                    |
| **Blocks**       | CQR-268 and CQR-269, which change the same cards.                                        |
| **Refined**      | No question round. The decisions are in [the redesign plan](../../features/admin-ui/redesign.md). |

> This file records the brief **as received**.

## Goal

The flag page's Overview tab matches the canvas.

## Decisions

- The Environments card has a row per environment with its description, its Protected badge
  and its switch.
- The Rules card has a tab per environment with its rule count. It opens on the first
  protected environment, or the first one when none is protected. Changing a rule keeps the
  open tab.
- A rule card shows its number, its description as the title, If and And lines, Serve and
  To, with the rollout as a bar and an inline percentage. Save to draft appears once the
  percentage changes.
- Lists longer than four values show four and "and N more".
- With a draft open, a rule that isn't in the live revision is marked New, and one that
  differs is marked Edited. Rules match by `origin_id`. A rule that only moved isn't marked.
- A rule on an attribute outside the schema keeps its amber line, now inside the card.
- String and number values show as code, and JSON as a code block.
- "Everyone else gets the default value" closes the list.
- Badges stay the kit's. The canvas's paler green and amber backgrounds in light mode would
  mean changing a kit file.

## Acceptance criteria

- [ ] Switches, order and percentages still save to the draft
- [ ] New and Edited match what the review lists
- [ ] A list of 204 IDs takes one line on a desktop
- [ ] With no environments, the page still links to create one
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark, as a viewer, an
      editor and an admin
- [ ] All seven gates pass
- [ ] The specs are updated to as-built
