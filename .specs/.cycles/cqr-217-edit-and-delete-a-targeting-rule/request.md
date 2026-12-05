# Request: Edit and delete a targeting rule

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-217](https://linear.app/cqr/issue/CQR-217/edit-and-delete-a-targeting-rule), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 5 of 7 for feature 3, Targeting rules. Created 2026-12-05. |
| **Branch**       | `feat/edit-and-delete-a-targeting-rule`, cut from `feat/add-a-targeting-rule` at `7d715c9`. The PR targets that branch.                         |
| **User framing** | "Start implementing each one of them. For each of them: create a cycle with plan.md and tasks.md, implement each task inside the cycle and commit after each, and create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. Edit, update and destroy on the nested rule resource.                                                                                   |
| **Size**         | Small to medium. The ticket estimates 2.5 hours.                                                                                                 |
| **Blocked by**   | [CQR-216](https://linear.app/cqr/issue/CQR-216), in review as PR #14.                                                                           |
| **Blocks**       | [CQR-218](https://linear.app/cqr/issue/CQR-218), reorder targeting rules.                                                                       |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page shows them: https://claude.ai/artifact/TN2CLni1EsfjpWFw6fdqoo |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

A rule, once added, can't be changed or removed.

## Requested change

From the ticket:

- `edit`, `update` and `destroy` in `src/http/handlers/flags/environments/rules.rs`,
  with the same validation as `store`.
- `resources/js/pages/Flags/Rules/Edit.tsx` with the delete dialog.
- Links from the rules in `Flags/Show.tsx`.

## Decisions (from the ticket)

1. `GET /flags/{flag}/environments/{environment}/rules/{rule}/edit`,
   `PUT /flags/{flag}/environments/{environment}/rules/{rule}` and
   `DELETE /flags/{flag}/environments/{environment}/rules/{rule}`.
2. The rule binds by id. A rule that doesn't belong to that flag and environment
   returns 404.
3. The edit form is CQR-216's component, filled in. Editing keeps the rule's position.
4. Delete is permanent, asks first in a Catalyst `Dialog`, and returns to the flag
   page. The other rules keep their positions.
5. Each rule on the flag page links to its edit form.

## Acceptance criteria

- [ ] Saving changes updates the rule and keeps its position
- [ ] Deleting removes only that rule
- [ ] A rule from another flag or environment returns 404 on edit, update and delete
- [ ] Validation matches CQR-216
- [ ] Feature tests cover update, delete, the 404s and validation
- [ ] `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`,
      `npm run types:check`, `npm run check`, `npm test` and `npm run build` pass
