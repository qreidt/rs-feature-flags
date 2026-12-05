# Request: Edit and delete a flag

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-207](https://linear.app/cqr/issue/CQR-207/edit-and-delete-a-flag), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 5 of 5 for feature 1, Feature flags. Created 2026-12-05. |
| **Branch**       | `feat/edit-and-delete-a-flag`, cut from `feat/create-a-flag` at `bf6f107` (`docs(CQR-206): hand off the cycle`). The PR targets that branch.    |
| **User framing** | "Start implementing each one of them. For each of them: create a cycle with plan.md and tasks.md, implement each task and commit after each, and open a PR against the branch of the issue before it." |
| **Type**         | Feature. Three routes, one form page and a dialog.                                                                                               |
| **Size**         | Medium. The ticket estimates 3 hours.                                                                                                            |
| **Blocked by**   | [CQR-206](https://linear.app/cqr/issue/CQR-206), create a flag. In review as PR #4.                                                              |
| **Blocks**       | Nothing. The last feature 1 ticket.                                                                                                              |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05.                                                            |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

A flag can be created and read, but not changed or removed.

## Requested change

From the ticket:

- `flags::edit` (`GET /flags/{key}/edit`) and `flags::update` (`PUT /flags/{key}`)
  behind `Authenticate`. An input struct with only `description` and the default value
  text, so a request can't change `key` or `value_type`.
- Validate the default value against the flag's stored type. After saving, redirect to
  `/flags/{key}`.
- `resources/js/pages/Flags/Edit.tsx` on `AppLayout`. Key and type show as read-only
  text. The default value input matches the flag's type.
- `flags::destroy` (`DELETE /flags/{key}`). The flag page gets Edit and Delete
  buttons. Delete opens a Catalyst `Dialog` naming the flag's key, and confirming
  deletes it and redirects to `/flags`.

## Decisions (from the ticket)

1. Key and type are fixed after creation. To change either, delete the flag and create
   a new one.
2. Delete is permanent in v1. There's no archive.

## Acceptance criteria

- [ ] `GET /flags/{key}/edit` renders the form with the current values
- [ ] Saving updates the description and default value, then redirects to the flag's
      page
- [ ] A default value that doesn't match the type shows an error on that field
- [ ] A request that sends a new `key` or `value_type` leaves both unchanged
- [ ] Delete asks for confirmation in a dialog, then removes the flag and returns to
      `/flags`
- [ ] Unknown keys return 404 on edit, update and delete
- [ ] Feature tests cover the update, the type mismatch, the fixed key and type, and
      the delete
- [ ] `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`,
      `npm run types:check`, `npm run check`, `npm test` and `npm run build` pass
