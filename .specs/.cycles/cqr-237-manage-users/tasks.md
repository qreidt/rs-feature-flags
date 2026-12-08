# Tasks: Manage users at /users

CQR-237. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/manage-users`, cut from `feat/protect-production-from-editors`. One commit
per task, with its checkbox update in the same commit.

- [x] **1. Let admins change roles and remove users**
  - Move CQR-237 to In Progress in Linear when this task starts.
  - Write the tests of approach 5 and see them fail.
  - Add `UserPolicy`, `is_last_admin`, the `users` handler, its routes and
    `auth.can.manage_users`, per approaches 1 to 3.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-237): let admins change roles and remove users`.
  - Result, 2026-12-07: CQR-237 moved to In Progress. The 9 new `tests/users.rs` tests
    failed first, to compile. Built as planned, and both risks came out fine:
    `lock_for_update` and `pluck` work on a model query, and `invalid!` inside
    `db::transaction` rolls back and comes out as a field error. As-built delta: the
    page moved into this task. The list test asserts the `Users/Index` component, and
    the framework checks that its file exists, so `cargo test` can't pass without it.
    Task 2 keeps the sidebar link and the browser check. `tests/roles.rs` checks
    `manage_users` per role and for a guest. `cargo test` passes 264, 9 of them new.
    `clippy` and `fmt --check` are clean.

- [x] **2. Add the users page**
  - Add `manage_users` to the `Can` type and the sidebar link, per approach 4.
    `Users/Index.tsx` came in task 1.
  - Check in the built-in browser as the seeded admin, editor and viewer, at 375 px and
    1280 px, light and dark: change a role, see a refused change, remove a user.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-237): add the users page`.
  - Result, 2026-12-07: `manage_users` is in the `Can` type, and the sidebar shows
    Users, with `UsersIcon`, after API keys, only when it's true. In the browser, as the
    seeded admin: the list showed everyone by name, the admin's own row "You" and an
    Admin badge with no select or Remove. Changing a local test user to Editor saved on
    change, and Remove's dialog named them and removed the row, at 1280 px light. At
    375 px dark the table scrolls sideways, like the other lists. As the seeded editor:
    no Users link, and `/users` answers 403. The errors can't be reached from the page,
    which offers no select or Remove on your own row; the tests cover them. All seven
    gates pass.

- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-237): record the as-built users page`.
  - Result, 2026-12-07: `architecture.md` has a CQR-237 block under Auth and 264 tests
    in the gates. `product.md` adds users to feature 7, and `roadmap.md` marks CQR-237
    implemented. `.specs/README.md` has the status and build status on this branch,
    `.cycles/README.md` the cycle entry, and `features/admin-ui/README.md` a design
    decision on the users page.

- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/protect-production-from-editors`,
    stacked on #34.
  - Move CQR-237 to In Review and link the PR.
  - Commit: `docs(CQR-237): hand off the cycle`.
  - Result, 2026-12-07: PR #35, https://github.com/qreidt/rs-feature-flags/pull/35,
    against `feat/protect-production-from-editors`, stacked on #34. CQR-237 is In
    Review with the PR linked. `roadmap.md` and `.cycles/README.md` record the PR.
