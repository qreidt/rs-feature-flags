# Request: Invite a user from /users

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-238](https://linear.app/cqr/issue/CQR-238/invite-a-user-from-users), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 5 of 10 for feature 7, Projects and roles. Created 2026-12-07. |
| **Branch**       | `feat/invite-a-user`, cut from `feat/manage-users` at `60faa26`. The PR targets that branch, stacked on #35. |
| **User framing** | Same request as [CQR-234](../cqr-234-add-a-role-to-every-user/request.md): one cycle per feature 7 ticket, a commit per task, and a PR against the previous ticket's branch. |
| **Type**         | Feature. A table and model, a policy, a resource handler, a form and a section of the users page. |
| **Size**         | Small to medium. The ticket estimates 4 hours.                                                                                                   |
| **Blocked by**   | [CQR-237](https://linear.app/cqr/issue/CQR-237/manage-users-at-users), in review as PR #35.                                                     |
| **Blocks**       | [CQR-239](https://linear.app/cqr/issue/CQR-239), where the invitee accepts.                                                                      |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/YLTcGqkmvYqBpLJ4Pgn55f |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

Users come from the seeder only. There is no way to give anyone else access.

## Requested change

An admin invites someone by email and role, and gets a link to send them. Step 6 lets the
invitee accept it.

## Decisions (from the ticket)

1. The `invitations` table: `id`, `email`, `role`, `token_hash` (64 characters,
   unique), `invited_by` (foreign key to `users`, null on delete), `expires_at`,
   `accepted_at` (nullable) and timestamps.
2. The token is 40 random letters and digits. As with API keys, the table keeps only its
   SHA-256 hash in hex, and the server shows the link once.
3. `Invitation::issue(email, role, &inviter)` creates the row and returns it with its
   link. `Invitation::find_pending(token)` hashes the token and finds an invitation that
   isn't accepted or expired.
4. A link expires 7 days after it's issued.
5. No email is sent: mail isn't configured. The admin copies the link from a callout
   shown once after saving, like a new API key's secret, and sends it themself.
6. "Invite user" on `/users` opens a form with email and role. An email that belongs to
   a user or to a pending invitation is a field error.
7. `/users` lists pending invitations under the users, with role, inviter and expiry
   date, each with Revoke, which deletes it after a confirmation.
8. Admins only, through `InvitationPolicy`.
9. The handler is `invitations`, with `create`, `store` and `destroy`.

The design page adds: the form's intro "You'll get a link to send them. It works once,
for 7 days.", the role hint "Viewers read. Editors change flags. Admins also run
environments, keys and users.", the button "Create link", the taken-email error
"Someone already uses this email.", and the callout "Invitation for {email}" with "Send
this link yourself. You won't see it again. It expires on {date}."

Files from the ticket: the migration, `src/models/invitation.rs` and `mod.rs`,
`src/http/handlers/invitations.rs` and `mod.rs`, `src/routes/web.rs`,
`Users/Index.tsx`, `Invitations/Create.tsx` and `tests/invitations.rs`.

## Acceptance criteria

- [ ] Only admins invite and revoke
- [ ] Saving an invitation shows its link once, and the table holds only the token's hash
- [ ] A user's email and a pending invitation's email are field errors
- [ ] Pending invitations show on `/users` with their expiry, and Revoke removes one
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark
- [ ] All seven gates pass
