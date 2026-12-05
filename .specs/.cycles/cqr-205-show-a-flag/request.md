# Request: Show a flag at /flags/{key}

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-205](https://linear.app/cqr/issue/CQR-205/show-a-flag-at-flagskey), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 3 of 5 for feature 1, Feature flags. Created 2026-12-05. |
| **Branch**       | `feat/show-a-flag`, cut from `feat/list-flags` at `69a798e` (`docs(CQR-204): hand off the cycle`). The PR targets that branch.                   |
| **User framing** | "Start implementing each one of them. For each of them: create a cycle with plan.md and tasks.md, implement each task and commit after each, and open a PR against the branch of the issue before it." |
| **Type**         | Feature. One route, one page.                                                                                                                    |
| **Size**         | Small. The ticket estimates 1.5 hours.                                                                                                           |
| **Blocked by**   | [CQR-204](https://linear.app/cqr/issue/CQR-204), the flags list. In review as PR #2.                                                             |
| **Blocks**       | [CQR-206](https://linear.app/cqr/issue/CQR-206), create a flag.                                                                                  |
| **Refined**      | No question round. The ticket's decision was confirmed with the user on 2026-12-05.                                                              |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

The flags list shows each flag in one row, with no page of its own. Features 2 and 3
need a page per flag to hang environments and rules on.

## Requested change

From the ticket:

- `flags::show`, route `GET /flags/{key}` behind `Authenticate`. Look the flag up by
  key and return 404 when none matches.
- `resources/js/pages/Flags/Show.tsx` on `AppLayout`: a heading with the key and a
  type `Badge`, then a Catalyst `DescriptionList` with the description, the default
  value (JSON pretty-printed for the json type) and the created and updated dates.
- Each row in the flags list links to its flag's page.

## Decisions (from the ticket)

1. Flag URLs use the key, such as `/flags/checkout-redesign`. Keys are unique and never
   change, so the URLs stay stable.

## Acceptance criteria

- [ ] `GET /flags/{key}` renders `Flags/Show` with the flag
- [ ] An unknown key returns 404
- [ ] A guest is redirected to `/login`
- [ ] Rows in the flags list link to `/flags/{key}`
- [ ] `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`,
      `npm run types:check`, `npm run check`, `npm test` and `npm run build` pass
