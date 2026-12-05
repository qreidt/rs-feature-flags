# Request: Show each flag's environments in the flags list

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-212](https://linear.app/cqr/issue/CQR-212/show-each-flags-environments-in-the-flags-list), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 5 of 5 for feature 2, Environments. Created 2026-12-05. |
| **Branch**       | `feat/show-environments-in-the-flags-list`, cut from `feat/turn-a-flag-on-or-off-per-environment` at `775c4f0`. The PR targets that branch.     |
| **User framing** | "Start implementing each one of them. For each of them: create a cycle with plan.md and tasks.md, implement each task and commit after each, and open a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. One eager load and one table column.                                                                                                    |
| **Size**         | Small. The ticket estimates 1.5 hours.                                                                                                           |
| **Blocked by**   | [CQR-211](https://linear.app/cqr/issue/CQR-211), turn a flag on or off per environment, in review as PR #9.                                     |
| **Blocks**       | Nothing. This completes feature 2.                                                                                                               |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page shows them: https://claude.ai/artifact/9FSBaxJSGYe3SuyWFXWMrC |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

To see where a flag is on, an admin has to open it.

## Requested change

From the ticket:

- `flags::index` eager-loads each flag's rows with `.with(Flag::flag_environments)` and
  passes every environment, oldest first.
- `Flags/Index.tsx` adds an Environments column: a Catalyst `Badge` per environment, in
  environment order, green with the key when on, zinc when off.

## Decisions (from the ticket)

1. One Environments column with a badge per environment, instead of a column per
   environment, so the table holds up past three or four environments.
2. Read-only. Switching stays on the flag page.

## Acceptance criteria

- [ ] Each row shows a badge per environment, in creation order, green when on and zinc
      when off
- [ ] The rows load with eager loading, not one query per flag
- [ ] A feature test checks the props for a flag that is on in one environment and off
      in another
- [ ] `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`,
      `npm run types:check`, `npm run check`, `npm test` and `npm run build` pass
