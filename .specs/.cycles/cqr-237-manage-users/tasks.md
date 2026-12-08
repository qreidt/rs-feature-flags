# Tasks: Manage users at /users

CQR-237. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/manage-users`, cut from `feat/protect-production-from-editors`. One commit
per task, with its checkbox update in the same commit.

- [ ] **1. Let admins change roles and remove users**
  - Move CQR-237 to In Progress in Linear when this task starts.
  - Write the tests of approach 5 and see them fail.
  - Add `UserPolicy`, `is_last_admin`, the `users` handler, its routes and
    `auth.can.manage_users`, per approaches 1 to 3.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-237): let admins change roles and remove users`.

- [ ] **2. Add the users page**
  - Add `Users/Index.tsx`, `manage_users` in the `Can` type and the sidebar link, per
    approach 4.
  - Check in the built-in browser as the seeded admin, editor and viewer, at 375 px and
    1280 px, light and dark: change a role, see a refused change, remove a user.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-237): add the users page`.

- [ ] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-237): record the as-built users page`.

- [ ] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/protect-production-from-editors`,
    stacked on #34.
  - Move CQR-237 to In Review and link the PR.
  - Commit: `docs(CQR-237): hand off the cycle`.
