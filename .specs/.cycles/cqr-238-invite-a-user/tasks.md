# Tasks: Invite a user from /users

CQR-238. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/invite-a-user`, cut from `feat/manage-users`. One commit per task, with its
checkbox update in the same commit.

- [x] **1. Store invitations**
  - Move CQR-238 to In Progress in Linear when this task starts.
  - Write the model tests of approach 4 and see them fail.
  - Add the migration, `Invitation`, its scope, `issue`, `find_pending`, the factory and
    `InvitationPolicy`, per approach 1. Run the migration locally.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-238): store invitations as hashed links`.
  - Result, 2026-12-07: CQR-238 moved to In Progress. Six model tests in
    `tests/invitations.rs` failed first, to compile, then passed: issuing keeps only the
    hash, tokens differ, `find_pending` skips other, expired and accepted ones, the
    factory's states against `is_pending`, removing the inviter nulls `invited_by`, and
    hashes are unique. Built as planned, with one as-built delta the macro asked for:
    `invited_by` is nullable, so the relation is `BelongsTo<Option<User>>`. The local
    migration ran. `cargo test` passes 270, 6 of them new. `clippy` and `fmt --check`
    are clean.

- [ ] **2. Invite and revoke from /users**
  - Write the HTTP tests of approach 4 and see them fail.
  - Add the `invitations` handler, its routes, `invitations` on `/users`, and the
    pages, per approaches 2 and 3.
  - Check in the built-in browser as the seeded admin, at 375 px and 1280 px, light and
    dark: invite, copy the link, see it gone after a reload, revoke.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-238): invite and revoke from the users page`.

- [ ] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-238): record the as-built invitations`.

- [ ] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/manage-users`, stacked on #35.
  - Move CQR-238 to In Review and link the PR.
  - Commit: `docs(CQR-238): hand off the cycle`.
