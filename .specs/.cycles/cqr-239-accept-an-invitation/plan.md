# Plan: Accept an invitation and set a password

CQR-239. Planned 2026-12-07. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small, about 3 hours. One guest page, one handler, one transaction.

## What changes

| Area        | Today                                  | After this cycle                                                    |
|-------------|----------------------------------------|---------------------------------------------------------------------|
| Routes      | `/invitations/{token}` is the 404 page | `GET` shows the form, `POST` creates the account, both for guests   |
| Accounts    | From the seeder only                   | From an invitation: its email and role, the invitee's name and password |
| Invitations | Issued and revoked                     | Accepted once: `accepted_at` set, the link dead after               |

## Approach

### 1. The routes

In the `RedirectIfAuthenticated` group, beside `/login`:

```rust
route.get("/invitations/{token}", invitation_acceptances::create);
route.post("/invitations/{token}", invitation_acceptances::store);
```

The router compares segments and a fixed one beats a parameter, so
`GET /invitations/create` still reaches `invitations::create` in the `Authenticate`
group. `laravel route:list` confirms it, and a test pins it: a guest opening
`/invitations/create` goes to `/login`, not to this ticket's 404.

### 2. The handler

`src/http/handlers/invitation_acceptances.rs`, a sub-resource of invitations:

```rust
#[laravel::input]
#[validate(anyone)]
pub struct NewAccount {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(
        required,
        password(min = 12).message("Use at least 12 characters."),
        confirmed.message("The passwords don't match."),
    )]
    password: Password,
}
```

| Action   | Does                                                                                   |
|----------|----------------------------------------------------------------------------------------|
| `create` | Finds the pending invitation by `Params<String>`, renders `Invitations/Accept` with its `email` and `role` |
| `store`  | In `db::transaction`: finds it again, `create!(User { name, email, password, role })`, sets `accepted_at`. After the commit, `auth.login(&user)` and a redirect to the dashboard |

- A missing invitation, in either action, is
  `laravel::abort_with(404, "This invitation link is no longer valid. Ask an admin for a new one.")`,
  which the `Error` page shows. Unknown, expired, revoked and used links all land there,
  since `find_pending` finds none of them.
- `find_pending` gains `lock_for_update`. Inside `store`'s transaction, a second submit
  of the same link waits for the first to commit, then finds it accepted and gets the
  404 instead of a duplicate-email error. Outside a transaction the lock lasts one
  statement.
- Signing in comes after the commit, so a rolled-back accept never leaves a session for
  a user that doesn't exist. The ticket's "one transaction" holds for the two writes.
- `email_verified_at` stays empty. The admin sent the link, not the app, so nothing
  proved the address.
- Validation runs before the handler: with a bad password and a dead link the invitee
  sees the field error first, then the 404 when the form reloads.

### 3. The page

`Invitations/Accept.tsx`, on `AuthLayout` like `Auth/Login`:

- `<Head title="Create your account" />`, the heading "Create your account", and "You
  were invited as an editor." with "a viewer", "an editor" or "an admin".
- Email: a read-only `Input` with `autoComplete="username"`, so password managers save
  the pair. Not a form field.
- Name (`autoComplete="name"`, `autoFocus`), Password and Confirm password
  (`autoComplete="new-password"`), each with its `ErrorMessage`.
- "Create account", full width.
- The `Form` posts to the page's own URL from `usePage().url`, so no prop repeats the
  token. `resetOnError` clears both passwords.

### 4. Tests

In `tests/invitations.rs`, issuing with `Invitation::issue` to get a real token:

| Test                                                  | Checks                                                                 |
|-------------------------------------------------------|------------------------------------------------------------------------|
| A valid link shows the form                           | `Invitations/Accept` with the email and role                           |
| Accepting creates the user and signs them in          | Redirect to `/dashboard`; the user has the name, the email and the role; `accepted_at` is set; the next page's `auth.user` is them; the new password works at `/login` |
| A used link is no longer valid                        | A second `GET` and `POST` get the 404 message; still one user          |
| Expired, revoked and unknown links are no longer valid | `GET` and `POST` each get the 404 message, and create nothing          |
| Bad input creates nothing                             | 11 characters: "Use at least 12 characters."; a mismatch: "The passwords don't match."; no name; no user, the invitation still pending |
| A signed-in user goes to the dashboard                | `GET` and `POST` redirect; the invitation stays pending                |
| `/invitations/create` is still the admin form         | A guest goes to `/login`                                               |

## Risks

- **Two parameter names at one position.** `/invitations/{token}` sits beside
  CQR-238's `DELETE /invitations/{invitation}`. If the router refuses two names there,
  the acceptance routes use `{invitation}` too and still read it as `Params<String>`.
- **The 404's message.** `abort_with` keeps its message in the `Error` page's
  `error.message`. If it doesn't reach the page, render the message from the handler
  with a 404 status instead.
