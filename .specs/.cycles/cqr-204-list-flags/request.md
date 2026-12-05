# Request: List flags at /flags

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-204](https://linear.app/cqr/issue/CQR-204/list-flags-at-flags), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 2 of 5 for feature 1, Feature flags. Created 2026-12-05. |
| **Branch**       | `feat/list-flags`, cut from `feat/add-the-flags-table-and-flag-model` at `ed5d613` (`docs(CQR-203): hand off the cycle`). The PR targets that branch. |
| **User framing** | "Start implementing each one of them. For each of them: create a cycle with plan.md and tasks.md, implement each task and commit after each, and open a PR against the branch of the issue before it." |
| **Type**         | Feature. One route, one page.                                                                                                                    |
| **Size**         | Small. The ticket estimates 2 hours.                                                                                                             |
| **Blocked by**   | [CQR-203](https://linear.app/cqr/issue/CQR-203), the flags table. In review as PR #1.                                                            |
| **Blocks**       | [CQR-205](https://linear.app/cqr/issue/CQR-205), the flag page.                                                                                  |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05.                                                            |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

The sidebar's Flags item links to `/flags`, which 404s. There is no way to see the
flags the database holds.

## Requested change

From the ticket:

- `src/http/handlers/flags.rs` with `index`. Route `GET /flags` in the `Authenticate`
  group.
- `resources/js/pages/Flags/Index.tsx` on `AppLayout`: a Catalyst `Table` with the key
  in monospace, a type `Badge`, the default value and last updated. A "Create flag"
  button in the heading, pointing at `/flags/create` (CQR-206).
- An empty state when there are no flags, like the dashboard's.

## Decisions (from the ticket)

1. Flags are sorted by key, 50 per page, with the kit's `Pagination`. No search until
   the list gets long.

## Acceptance criteria

- [ ] `GET /flags` renders `Flags/Index` with the flags sorted by key, 50 per page
- [ ] A guest visiting `/flags` is redirected to `/login`
- [ ] With no flags, the page shows the empty state
- [ ] The sidebar's current-item bar moves from Dashboard to Flags. This is the
      `motion` 15 runtime check from the roadmap risks. If it fails, fall back to
      `motion@^12`
- [ ] `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`,
      `npm run types:check`, `npm run check`, `npm test` and `npm run build` pass
