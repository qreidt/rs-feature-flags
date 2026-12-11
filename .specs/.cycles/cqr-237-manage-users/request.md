# Request: Manage users at /users

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-237](https://linear.app/cqr/issue/CQR-237/manage-users-at-users), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 4 of 10 for feature 7, Projects and roles. Created 2026-12-07. |
| **Branch**       | `feat/manage-users`, cut from `feat/protect-production-from-editors` at `1874b81`. The PR targets that branch, stacked on #34. |
| **User framing** | Same request as [CQR-234](../cqr-234-add-a-role-to-every-user/request.md): one cycle per feature 7 ticket, a commit per task, and a PR against the previous ticket's branch. |
| **Type**         | Feature. A policy, a resource handler with three actions, a page and a sidebar link. |
| **Size**         | Small to medium. The ticket estimates 4 hours.                                                                                                   |
| **Blocked by**   | [CQR-236](https://linear.app/cqr/issue/CQR-236/protect-production-from-editors), in review as PR #34.                                           |
| **Blocks**       | [CQR-238](https://linear.app/cqr/issue/CQR-238), which adds invitations to the same page.                                                        |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/YLTcGqkmvYqBpLJ4Pgn55f |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

Roles exist and are enforced, but the only way to change one is the database. Nobody can
see who has access or take it away.

## Requested change

Admins see who has access, change a user's role and remove a user.

## Decisions (from the ticket)

1. `/users` lists users by name: name, email, a role badge and the date added. Admins
   only: editors and viewers get a 403 and see no Users link in the sidebar.
2. Each row has a role select that saves on change, and Remove behind a confirmation
   dialog that names the user.
3. Nobody changes their own role or removes themself, and the last admin can't be
   demoted or removed. Each shows an error and changes nothing.
4. Removing a user deletes the row. Their session and remember cookie stop working on
   their next request.
5. `UserPolicy` with `view_any`, `update` and `delete`, admins only.
6. The handler is `users`, with `index`, `update` and `destroy`. Step 5 adds invitations
   to the same page.

The design page adds: your own row shows "You" and your role as a badge, with no select
and no Remove; the dialog reads "Remove {name}?" and "They lose access on their next
request. This can't be undone."; demoting the last admin shows "Keep at least one
admin."

Files from the ticket: `src/http/handlers/users.rs` and `mod.rs`, `src/models/user.rs`,
`src/routes/web.rs`, `resources/js/pages/Users/Index.tsx`,
`resources/js/layouts/app-layout.tsx` and `tests/users.rs`.

## Acceptance criteria

- [ ] Only admins reach `/users`, and only admins see its sidebar link
- [ ] An admin changes another user's role, and that user's next page carries the new
      role
- [ ] Changing your own role, removing yourself, and demoting or removing the last admin
      each show an error and change nothing
- [ ] A removed user is signed out on their next request
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark
- [ ] All seven gates pass
