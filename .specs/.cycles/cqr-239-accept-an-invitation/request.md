# Request: Accept an invitation and set a password

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-239](https://linear.app/cqr/issue/CQR-239/accept-an-invitation-and-set-a-password), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 6 of 10 for feature 7, Projects and roles. Created 2026-12-07. |
| **Branch**       | `feat/accept-an-invitation`, cut from `feat/invite-a-user` at `3d50884`. The PR targets that branch, stacked on #36. |
| **User framing** | Same request as [CQR-234](../cqr-234-add-a-role-to-every-user/request.md): one cycle per feature 7 ticket, a commit per task, and a PR against the previous ticket's branch. |
| **Type**         | Feature. A guest page with a form, a sub-resource handler, and a transaction that creates a user. |
| **Size**         | Small. The ticket estimates 3 hours.                                                                                                             |
| **Blocked by**   | [CQR-238](https://linear.app/cqr/issue/CQR-238/invite-a-user-from-users), in review as PR #36.                                                  |
| **Blocks**       | [CQR-240](https://linear.app/cqr/issue/CQR-240), the projects table.                                                                             |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/YLTcGqkmvYqBpLJ4Pgn55f |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

Admins can issue invitation links (CQR-238), but nothing serves them. People still get
an account only from the seeder.

## Requested change

The invitee opens the link, picks a name and password, and lands on the dashboard signed
in with the invited role. It replaces the seeder as the way people get an account in
production.

## Decisions (from the ticket)

1. `GET /invitations/{token}` and `POST /invitations/{token}`, behind
   `RedirectIfAuthenticated`, so a signed-in user who opens a link goes to the
   dashboard.
2. Accepting doesn't fit the `invitations` handler's verbs, so it's its own
   sub-resource: `invitation_acceptances`, with `create` and `store`.
3. The page shows the invited email, fixed, and asks for a name and a password with
   confirmation. Passwords need at least 12 characters.
4. In one transaction, accepting creates the user with the invitation's email and role,
   marks the invitation accepted, signs the user in and redirects to the dashboard.
5. An unknown, expired, revoked or used link answers 404 with "This invitation link is
   no longer valid. Ask an admin for a new one."
6. The sign-in page doesn't change.

The design page adds: the title "Create your account", the line "You were invited as an
editor." (the role filling in), the fields Email (read-only), Name, Password and Confirm
password, the error "Use at least 12 characters.", and the full-width button "Create
account". It also asks to check in `laravel route:list` that `/invitations/create` wins
over `/invitations/{token}`, and to nest the admin routes under `/users/invitations` if
it doesn't.

Files from the ticket: `src/http/handlers/invitation_acceptances.rs` and `mod.rs`,
`src/routes/web.rs`, `resources/js/pages/Invitations/Accept.tsx` and
`tests/invitations.rs`.

## Acceptance criteria

- [ ] A valid link creates the user with its email and role, signs them in and opens the dashboard
- [ ] The same link fails the second time, and so do expired and revoked links
- [ ] A short or mismatched password is a field error and creates nothing
- [ ] A signed-in user who opens a link goes to the dashboard
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark
- [ ] All seven gates pass
