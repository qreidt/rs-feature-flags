# Request: List and create environments at `/environments`

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-209](https://linear.app/cqr/issue/CQR-209/list-and-create-environments-at-environments), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 2 of 5 for feature 2, Environments. Created 2026-12-05. |
| **Branch**       | `feat/list-and-create-environments`, cut from `feat/add-the-environments-table-and-environment-model` at `f699d90`. The PR targets that branch. |
| **User framing** | "Start implementing each one of them. For each of them: create a cycle with plan.md and tasks.md, implement each task and commit after each, and open a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. Two pages, three handlers, one fill struct.                                                                                             |
| **Size**         | Medium. The ticket estimates 3 hours.                                                                                                            |
| **Blocked by**   | [CQR-208](https://linear.app/cqr/issue/CQR-208), the table and model, in review as PR #6.                                                       |
| **Blocks**       | [CQR-210](https://linear.app/cqr/issue/CQR-210), edit and delete an environment.                                                                |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page shows them: https://claude.ai/artifact/9FSBaxJSGYe3SuyWFXWMrC |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

Environments exist in the database but have no screen. The sidebar's Environments item
is a 404.

## Requested change

From the ticket:

- `src/http/handlers/environments.rs`: `index` (`GET /environments`), `create`
  (`GET /environments/create`) and `store` (`POST /environments`), behind
  `Authenticate`. Register `/environments/create` before any
  `/environments/{environment}` route.
- A `NewEnvironment` fill struct. `key` has the same rules as `NewFlag::key`: required,
  at most 64 characters, the key format, not `create`, unique on `Environment::key`.
  `description` is optional, at most 1000 characters. After saving, redirect to
  `/environments`.
- `resources/js/pages/Environments/Index.tsx`, attached to `AppLayout`: a Catalyst table
  with key (monospace), description and created date, oldest first, and a "Create
  environment" button. With none, the shared `EmptyState`.
- `resources/js/pages/Environments/Create.tsx`: key and description, with errors under
  each field. The form says the key can't change later.
- `resources/js/types/index.ts` adds `Environment`.

## Decisions (from the ticket)

1. No page per environment. CQR-210 links each row to its edit form.
2. The list isn't paginated. A team has a handful of environments.

## Acceptance criteria

- [ ] `GET /environments` lists every environment, oldest first, and guests go to
      `/login`
- [ ] With no environments, the page shows the empty state and a "Create environment"
      button
- [ ] Creating an environment saves it and returns to the list
- [ ] A bad key format, a duplicate key and the reserved key `create` each show an error
      under the key field
- [ ] The sidebar's Environments item is current on these pages
- [ ] Feature tests cover the list, the guest redirect, creating, and each key error
- [ ] `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`,
      `npm run types:check`, `npm run check`, `npm test` and `npm run build` pass
