# Plan: Add a role to every user

CQR-234. Planned 2026-12-07. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small, about 2 hours. One column on `users`, read as an enum, like `ValueType`
on `flags`.

## What changes

| Area        | Today                              | After this cycle                                                          |
|-------------|------------------------------------|---------------------------------------------------------------------------|
| Schema      | `users` has no role                | `users.role`, a string of at most 16 characters, default `viewer`. Existing rows become `admin` |
| Model       | `User`                             | `User.role: Role`, `#[default]`, plus `can_edit()` and `is_admin()`       |
| Factory     | Plain users                        | Admins by default, with `editor()` and `viewer()` states                  |
| Shared prop | `auth.user`: `id`, `name`, `email` | Adds `role`                                                               |
| Seeder      | `test@example.com`                 | Also `editor@example.com` and `viewer@example.com`, password `password`   |
| UI          | Unchanged                          | Unchanged. The type gains `role`, and CQR-235 reads it                    |

## Approach

### 1. Migration

`laravel make:migration add_role_to_users_table`:

```rust
tx.schema()
    .alter("users", |table| {
        table.string("role").length(16).default("viewer");
    })
    .await?;

// In v1 every user could change everything, so nobody loses access.
tx.query("UPDATE users SET role = 'admin'").statement().await?;
```

- Both statements run in the migration's transaction, so a database never has the column
  without the backfill.
- No index: nothing filters users by role except CQR-237's last-admin count, on a table
  of a few dozen rows.

### 2. Model and factory

In `src/models/user.rs`, beside `User`:

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Viewer,
    Editor,
    Admin,
}

impl User {
    pub fn can_edit(&self) -> bool {
        matches!(self.role, Role::Editor | Role::Admin)
    }

    pub fn is_admin(&self) -> bool {
        self.role == Role::Admin
    }
}
```

- `#[default] pub role: Role`, so `create!(User { .. })` without a role gets the column's
  `viewer` back, as decision 1 asks.
- `UserFactory::definition` sets `role: Role::Admin`. `editor()` and `viewer()` are
  states, like `unverified()`.
- `Role` is exported from `models` beside `User`.

### 3. Shared prop

`HandleInertiaRequests::share` adds `"role": user.role` to `auth.user`. The type gains
`role: Role`, with `export type Role = 'viewer' | 'editor' | 'admin'`.

### 4. Seeder

`database` creates the three users through the factory: `test@example.com` as is, then
`editor@example.com` with `editor()` and `viewer@example.com` with `viewer()`. Names
come from the design page's sample rows: Ana Souza and Bruno Lima.

### 5. Tests

`tests/users.rs`:

| Test                                              | Checks                                                       |
|---------------------------------------------------|--------------------------------------------------------------|
| A user created without a role is a viewer         | `create!(User { name, email, password })` reads back `Role::Viewer` |
| The factory makes admins, editors and viewers     | Default, `editor()` and `viewer()`                           |
| Every role saves and loads                        | `update!` to each, then `User::find` returns it              |
| A role the enum doesn't know fails to load        | `UPDATE users SET role = 'owner'` with `db::query!`, then `User::find` is an error |
| Roles decide `can_edit` and `is_admin`            | The three-row table                                          |
| Pages get the user's role                         | `/dashboard` as an editor has `auth.user.role` `editor`      |
| The seeder adds one user per role                 | `seeders::database`, then the three emails with their roles  |

"Existing users are admins after the migration" can't run in `cargo test`: the test
database migrates empty. It's checked by running `laravel migrate` on the local
database, whose `test@example.com` predates the column.

## Risks

- **`#[default]` on an enum field.** `models.md` shows it on numbers and booleans. If the
  macro needs `Default` for the type, derive it with `#[default] Viewer`.
- **An unknown role.** Loading the row should fail to decode. If the framework maps it to
  some fallback instead, the test records what it does.
