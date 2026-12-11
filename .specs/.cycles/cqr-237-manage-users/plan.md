# Plan: Manage users at /users

CQR-237. Planned 2026-12-07. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small to medium, about 4 hours.

## What changes

| Area           | Today                         | After this cycle                                                       |
|----------------|-------------------------------|------------------------------------------------------------------------|
| Users          | Changed only in the database  | `/users` lists them; admins change roles and remove users              |
| Policies       | Four, from CQR-235            | Adds `UserPolicy`: `view_any`, `update`, `delete`, admins only          |
| `auth.can`     | Four booleans                 | Adds `manage_users`, from `UserPolicy::view_any`                        |
| Sidebar        | Five links                    | Adds Users, after API keys, when `auth.can.manage_users`               |

## Approach

### 1. The policy and the last-admin check

In `src/models/user.rs`, beside the model:

```rust
pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn view_any(user: &User) -> bool { user.is_admin() }
    pub fn update(user: &User, _other: &User) -> bool { user.is_admin() }
    pub fn delete(user: &User, _other: &User) -> bool { user.is_admin() }
}
```

The self and last-admin rules are errors on the page, not 403s, so they live in the
handler, not the policy. `User::is_last_admin(&self)` says whether no other user is an
admin. It reads the admins' ids with `lock_for_update`, so a caller runs it in the
transaction that changes the role or deletes the row.

The two rules overlap. Only admins act, so in one request the last admin can only be the
one acting, and the self rule already stops them. The locked check is for two admins
demoting or removing each other at the same moment: without the lock both would see the
other still an admin, and none would be left.

### 2. The handler

`src/http/handlers/users.rs`, routes in the `Authenticate` group:

| Route                 | Action    | Checks                                                                 |
|-----------------------|-----------|------------------------------------------------------------------------|
| `GET /users`          | `index`   | `UserPolicy::view_any`. Props: `users`, ordered by name                |
| `PUT /users/{user}`   | `update`  | `ChangeRole { role: Role }` with `authorize(UserPolicy::update, route("user"))`. Then: yourself is a `role` error, "You can't change your own role."; in a transaction, a demotion of the last admin is a `role` error, "Keep at least one admin."; else save |
| `DELETE /users/{user}` | `destroy` | `UserPolicy::delete`. Then: yourself is a `user` error, "You can't remove yourself."; in a transaction, the last admin is a `user` error, "Keep at least one admin."; else delete |

Both writes redirect to `/users`. A user's JSON already skips the password and the
remember token.

Removing the row is enough to sign someone out: the session guard loads the user by id
on every request, finds nothing and treats them as a guest, and the remember cookie's
token lived on the deleted row.

### 3. Shared props

`auth.can.manage_users` = `request.can(UserPolicy::view_any, ())`. The sidebar shows
Users, with `UsersIcon`, only when it's true.

### 4. The page

`resources/js/pages/Users/Index.tsx`, following the design page:

- Heading "Users". A table of Name, Email, Role, Added and an actions column.
- Your own row: "You" as a zinc badge after the name, the role as a badge, no select,
  no Remove.
- Every other row: a native `Select` of Viewer, Editor and Admin, labelled "Role for
  {name}", that `router.put`s on change with `preserveScroll`. Its value comes from the
  props, so a refused change snaps back. Remove opens a dialog: "Remove {name}?", "They
  lose access on their next request. This can't be undone.", Cancel and a red Remove.
- An error from either write shows above the table, from `errors.role` or `errors.user`.

`User` and `Role` types exist. The page adds no new type.

### 5. Tests

`tests/users.rs`:

| Test                                                    | Checks                                                       |
|---------------------------------------------------------|--------------------------------------------------------------|
| Only admins reach the users page and its writes         | A guest goes to sign in; a viewer and an editor get 403 from `GET`, `PUT` and `DELETE` |
| Users are listed by name                                | The `users` prop's order                                     |
| An admin changes a role, and the user's next page has it | Signed in through `/login`, the user's next page shares the new role |
| A role must be one of the three                         | `owner` is a `role` error                                    |
| You can't change your own role                          | A `role` error, the role unchanged                           |
| You can't remove yourself                               | A `user` error, the row still there                          |
| The last admin can't be demoted or removed              | Through `is_last_admin`: true for a lone admin, false with two, and false for an editor beside one |
| A removed user is signed out on their next request      | Signed in with Remember me, removed, then sent to `/login`   |
| An admin removes a user                                 | The row is gone                                              |

`tests/roles.rs`: `auth.can` gains `manage_users`.

## Risks

- **`lock_for_update` on a model query.** The guide shows it on `db::table`. If the
  model builder lacks it, `is_last_admin` uses `db::table("users")` for the ids.
- **`invalid!` inside `db::transaction`.** It returns an error from the closure, which
  rolls back. If the error doesn't come out as a validation error, the check runs before
  the transaction's write, returning a `bool`.
