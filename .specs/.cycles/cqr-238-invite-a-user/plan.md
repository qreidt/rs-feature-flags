# Plan: Invite a user from /users

CQR-238. Planned 2026-12-07. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small to medium, about 4 hours. It copies the API key's issue-once pattern.

## What changes

| Area        | Today                     | After this cycle                                                         |
|-------------|---------------------------|--------------------------------------------------------------------------|
| Tables      | No invitations            | `invitations`, one row per link, holding the token's hash only           |
| `/users`    | Users                     | "Invite user", the new link's callout, and pending invitations with Revoke |
| Routes      | —                         | `GET /invitations/create`, `POST /invitations`, `DELETE /invitations/{invitation}` |

## Approach

### 1. The table and model

Migration `create_invitations_table`:

```rust
table.id();
table.string("email");
table.string("role").length(16);
table.string("token_hash").length(64).unique();
table.foreign_id("invited_by").nullable().references("users").null_on_delete();
table.timestamp("expires_at");
table.timestamp("accepted_at").nullable();
table.timestamps();
```

`src/models/invitation.rs`:

- `Invitation` with `role: Role`, `#[serde(skip)] token_hash`, `invited_by:
  Option<u64>`, and `#[belongs_to(foreign_key = "invited_by")] inviter: BelongsTo<User>`.
- `Invitation::issue(email, role, &inviter) -> (Invitation, String)`: a token of
  `str::random(40)`, the row with its SHA-256 hex and `expires_at` 7 days out, and the
  link `{APP_URL}/invitations/{token}`. `APP_URL`, as the API key's `curl` call uses,
  because the admin pastes the link elsewhere.
- `Invitation::is_pending()`, a scope: not accepted and `expires_at` in the future.
- `Invitation::find_pending(token)`: the hash and the scope.
- `InvitationPolicy`: `create` and `delete`, admins only.
- `InvitationFactory`, an editor's invitation to a fake email, issued 7 days out, for
  tests, with `expired()` and `accepted()` states.

The token never reaches the database, the JSON or a log.

### 2. The handler

`src/http/handlers/invitations.rs`, in the `Authenticate` group:

| Route                              | Action    | Does                                                                       |
|------------------------------------|-----------|----------------------------------------------------------------------------|
| `GET /invitations/create`          | `create`  | `InvitationPolicy::create`, then `Invitations/Create`                      |
| `POST /invitations`                | `store`   | `NewInvitation { email, role }` with `authorize(InvitationPolicy::create)`. Lowercases the email, then a user's email is an `email` error, "Someone already uses this email.", and a pending invitation's is "There's already a pending invitation for this email." Issues, flashes `issued_invitation` (email, link, expiry) and redirects to `/users` |
| `DELETE /invitations/{invitation}` | `destroy` | `InvitationPolicy::delete`, deletes, redirects to `/users`                 |

Emails are lowercased before the checks and the insert, as sign-in lowercases them
(CQR-201), so `Ana@example.com` matches `ana@example.com`. An expired or accepted
invitation doesn't block a new one.

`users::index` adds `invitations`: the pending ones, with their inviter, soonest expiry
first.

### 3. The pages

- `Invitations/Create.tsx`: back to Users, "Invite user", the intro, an email `Input`,
  a role `Select` (Viewer first, the default) with the hint, Cancel and "Create link".
- `Users/Index.tsx`: "Invite user" in the header. After saving, a green callout like the
  API key's: "Invitation for {email}", "Send this link yourself. You won't see it again.
  It expires on {date}.", the link and Copy. Under the users, "Pending invitations":
  email, role, invited by ("Someone removed" when the inviter is gone), expires, and
  Revoke behind a dialog, "Revoke the invitation for {email}?", "The link stops
  working. This can't be undone." Nothing pending, no section.
- Types: `Invitation` and `IssuedInvitation`.

### 4. Tests

`tests/invitations.rs`:

| Test                                                        | Checks                                                   |
|-------------------------------------------------------------|----------------------------------------------------------|
| Issuing keeps only the token's hash                         | 40 letters and digits in the link, the hash in the row, no token in the JSON, expiry 7 days out |
| Every invitation gets its own token                         | Two issues, two hashes                                   |
| `find_pending` finds a pending invitation by its token      | And nothing for another token, an expired or an accepted one |
| Only admins invite and revoke                               | A viewer and an editor get 403 from the form, the store and the delete |
| Saving shows the link once                                  | The flash's link finds the row through `find_pending`; a reload has no flash |
| Emails are saved lowercase                                  | `Lia@Example.com` saved as `lia@example.com`             |
| A user's email is a field error                             | Including in other case                                  |
| A pending invitation's email is a field error               | And an expired one's isn't                               |
| Bad input                                                   | No email, not an email, an unknown role                  |
| `/users` lists pending invitations                          | With inviter, soonest expiry first, without expired or accepted ones, without the hash |
| Revoke deletes the invitation                               |                                                          |
| Removing the inviter keeps the invitation                   | `invited_by` becomes null                                |

## Risks

- **`#[belongs_to(foreign_key = "invited_by")]`.** The guide shows `foreign_key` with
  `owner_key`. If the eager load misbehaves, the users page loads the inviters itself.
- **Route order.** `/invitations/create` and CQR-239's `/invitations/{token}` share a
  prefix. Only the create route exists now; CQR-239 checks `route:list`.
