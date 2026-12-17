# Request: Search flags and list the ones with drafts

|                  |                                                                                          |
|------------------|------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-265](https://linear.app/cqr/issue/CQR-265/search-flags-and-list-the-ones-with-drafts), team `CQR`, project "rs-feature-flags", milestone "Redesign". Step 3 of 9. Created 2026-12-16. |
| **Branch**       | `feat/search-flags`, cut from `feat/lists-in-cards`, CQR-264's hand-off. The PR targets that branch. |
| **User framing** | "I want you to start implementing each one of issues for this item. For each of them: start by creating a cycle with plan.md and tasks.md and commit them, start implementing each task inside the cycle, commit after finishing each of them." |
| **Type**         | Design, with two filters and two counts in `flags::index`.                               |
| **Size**         | Medium.                                                                                  |
| **Blocked by**   | [CQR-264](https://linear.app/cqr/issue/CQR-264), in review as PR #63.                    |
| **Blocks**       | [CQR-266](https://linear.app/cqr/issue/CQR-266), the flag page's tabs.                    |
| **Refined**      | No question round. The decisions are in [the redesign plan](../../features/admin-ui/redesign.md). The columns are the user's own edit to the canvas. |

> This file records the brief **as received**.

## Goal

The flag list matches the canvas: a search, a Drafts tab, and the new columns.

## Decisions

- `FlagFilter` gains `search`, which matches any part of the key, and `status=draft`, which
  keeps flags with an open draft. Both combine with `project`, and paging keeps all three.
- The props gain the two tabs' counts. Both counts respect the search and the project.
- The columns are Key, Project, Active rules, Type, Default and Last updated.
- "Active rules" counts the live revision's rules in the environments where the flag is on.
  Rules in an environment that's off serve nobody, so they don't count.
- The count comes from `with_count` on each live environment row, so no rules are loaded.
  `activeRules(flag)` replaces `enabledEnvironmentIds`, which has no other use.
- The list no longer says where a flag is on, or which flags have a draft. The Drafts tab
  finds the drafts, and the flag page shows the switches.
- A JSON flag's Default cell is empty.
- Typing searches after a short pause and replaces the history entry.
- "No flags match" offers "Show all flags". The existing empty states for no flags and empty
  projects stay.
- Pages stay at 50 flags. The canvas's 10 is there to show the paging.

## Acceptance criteria

- [ ] `/flags?search=checkout&status=draft&project=none` applies all three, and page 2 keeps
      them
- [ ] Rules in an environment where the flag is off don't count
- [ ] A draft's unpublished rules don't count
- [ ] A published or discarded draft leaves the Drafts tab
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark, as a viewer, an
      editor and an admin
- [ ] All seven gates pass
- [ ] The specs are updated to as-built
