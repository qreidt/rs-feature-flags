# Request: Reorder targeting rules

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-218](https://linear.app/cqr/issue/CQR-218/reorder-targeting-rules), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 6 of 7 for feature 3, Targeting rules. Created 2026-12-05. |
| **Branch**       | `feat/reorder-targeting-rules`, cut from `feat/edit-and-delete-a-targeting-rule` at `fb7d599`. The PR targets that branch.                      |
| **User framing** | "Start implementing each one of them. For each of them: create a cycle with plan.md and tasks.md, implement each task inside the cycle and commit after each, and create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. A sub-resource for a verb outside CRUD.                                                                                                 |
| **Size**         | Small. The ticket estimates 2 hours.                                                                                                             |
| **Blocked by**   | [CQR-217](https://linear.app/cqr/issue/CQR-217), in review as PR #15.                                                                           |
| **Blocks**       | [CQR-219](https://linear.app/cqr/issue/CQR-219), test attributes on the flag page.                                                              |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page shows them: https://claude.ai/artifact/TN2CLni1EsfjpWFw6fdqoo |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

Rules run in the order they were added, and the first match wins, so an admin who adds
a narrow rule after a broad one can't make the narrow one run first.

## Requested change

From the ticket:

- `src/http/handlers/flags/environments/rules/position.rs`: `update`, with a
  `MoveRule` input holding a `Direction` enum.
- The buttons in `Flags/Show.tsx`, sending `router.put` with `preserveScroll`.

## Decisions (from the ticket)

1. Each rule gets Move up and Move down buttons. The first rule has no Move up, and the
   last has no Move down. No drag and drop in v1.
2. Moving is a sub-resource, as AGENTS.md asks for verbs outside CRUD:
   `PUT /flags/{flag}/environments/{environment}/rules/{rule}/position` with
   `direction` `up` or `down`.
3. It swaps positions with the neighbor in one transaction. At either end it changes
   nothing.
4. The page keeps its scroll position after a move.

## Acceptance criteria

- [ ] Move up and Move down swap the rule with its neighbor and nothing else
- [ ] Moving the first rule up, or the last one down, changes nothing
- [ ] The new order survives a reload
- [ ] Other environments' rules don't move
- [ ] A rule from another flag or environment returns 404
- [ ] `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`,
      `npm run types:check`, `npm run check`, `npm test` and `npm run build` pass
