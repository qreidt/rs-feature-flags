# Request: Edit and delete an environment

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-210](https://linear.app/cqr/issue/CQR-210/edit-and-delete-an-environment), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 3 of 5 for feature 2, Environments. Created 2026-12-05. |
| **Branch**       | `feat/edit-and-delete-an-environment`, cut from `feat/list-and-create-environments` at `56f3815`. The PR targets that branch.                   |
| **User framing** | "Start implementing each one of them. For each of them: create a cycle with plan.md and tasks.md, implement each task and commit after each, and open a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. One page, three handlers, one fill struct.                                                                                              |
| **Size**         | Small. The ticket estimates 2 hours.                                                                                                             |
| **Blocked by**   | [CQR-209](https://linear.app/cqr/issue/CQR-209), list and create, in review as PR #7.                                                           |
| **Blocks**       | [CQR-211](https://linear.app/cqr/issue/CQR-211), turn a flag on or off per environment.                                                         |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page shows them: https://claude.ai/artifact/9FSBaxJSGYe3SuyWFXWMrC |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

An environment can be created but not changed or removed.

## Requested change

From the ticket:

- `environments::edit` (`GET /environments/{key}/edit`), `environments::update`
  (`PUT /environments/{key}`) and `environments::destroy` (`DELETE /environments/{key}`),
  behind `Authenticate`.
- An `EditEnvironment` fill struct with only `description`, so a request can't change
  `key`. After saving, redirect to `/environments`.
- `resources/js/pages/Environments/Edit.tsx`: the key as a disabled field and the
  description. A Delete button opens a Catalyst `Dialog` that names the key. Confirming
  deletes the environment and returns to `/environments`.
- List rows link to the edit form.

## Decisions (from the ticket)

1. The key is fixed after creation, as with flags. To rename one, delete it and create a
   new one.
2. Delete is permanent. It also removes every flag's state in that environment, through
   CQR-211's foreign key. The dialog says so.

## Acceptance criteria

- [ ] `GET /environments/{key}/edit` renders the form with the current values
- [ ] Saving updates the description and returns to the list
- [ ] A request that sends a new `key` leaves it unchanged
- [ ] Delete asks in a dialog, then removes the environment and returns to the list
- [ ] Unknown keys return 404 on edit, update and delete
- [ ] Feature tests cover the update, the fixed key, the delete and the 404s
- [ ] `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`,
      `npm run types:check`, `npm run check`, `npm test` and `npm run build` pass
