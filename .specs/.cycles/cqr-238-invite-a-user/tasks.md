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

- [x] **2. Invite and revoke from /users**
  - Write the HTTP tests of approach 4 and see them fail.
  - Add the `invitations` handler, its routes, `invitations` on `/users`, and the
    pages, per approaches 2 and 3.
  - Check in the built-in browser as the seeded admin, at 375 px and 1280 px, light and
    dark: invite, copy the link, see it gone after a reload, revoke.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-238): invite and revoke from the users page`.
  - Result, 2026-12-07: eight HTTP tests failed first, then passed: non-admins get 403
    on all three routes, the form renders, saving flashes a link that finds the
    lowercased invitation and is gone after a reload, taken and pending emails are field
    errors, bad input is rejected, `/users` lists pending invitations without their
    hash, and revoking deletes one. Built as planned. Browser check as the seeded admin at 1280 px
    light and 375 px dark: an existing user's email got "Someone already uses this
    email.", a new one showed the callout with the link and Copy, a reload dropped it,
    and Revoke emptied the list. The Copy button is the existing `CopyButton`; its
    clipboard write was not exercised in the pane. One as-built fix: at 375 px the
    `sr-only` "Actions" header escaped the table's scroll box and widened the page to
    624 px, which pushed the Revoke dialog off-screen. `relative` on that header fixes
    both tables on `/users`. `/api-keys` has the same overflow (491 px) and is left as
    it was. Gates: `cargo test` 278 (8 new), `clippy` and `fmt --check` clean,
    `types:check`, `check`, `npm test` 555 and `build` pass.

- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-238): record the as-built invitations`.
  - Result, 2026-12-07: `architecture.md` has CQR-238 under Auth (policy, handler,
    lowercasing, the one-time flash) and Data (the table, the model, the factory), the
    14 tests in the `cargo test` row, 278 in all, and two new known gaps: links lead
    nowhere until CQR-239, and `/api-keys` overflows at 375 px. `product.md`, the
    status in `.specs/README.md` and `roadmap.md` (implemented) say what admins can do
    now. `features/admin-ui/README.md` records the pages' copy, and
    `.cycles/README.md` the cycle with its two as-built deltas.

- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/manage-users`, stacked on #35.
  - Move CQR-238 to In Review and link the PR.
  - Commit: `docs(CQR-238): hand off the cycle`.
  - Result, 2026-12-07: PR #36 against `feat/manage-users`, stacked on #35. CQR-238 is
    In Review with the PR linked. `roadmap.md` and `.cycles/README.md` name the PR.
