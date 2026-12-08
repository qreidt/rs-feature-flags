# Tasks: Accept an invitation and set a password

CQR-239. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/accept-an-invitation`, cut from `feat/invite-a-user`. One commit per task,
with its checkbox update in the same commit.

- [x] **1. Accept a valid link**
  - Move CQR-239 to In Progress in Linear when this task starts.
  - Write the tests for a valid link, accepting, the signed-in redirect and the admin
    form's route, and see them fail.
  - Add the routes, `invitation_acceptances` and `Invitations/Accept`, per approaches 1
    to 3. Check `laravel route:list`.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-239): accept an invitation and sign in`.
  - Result, 2026-12-07: CQR-239 moved to In Progress. Of four new tests, the three for
    the form, accepting and the signed-in redirect failed first; the guest-on-
    `/invitations/create` guard passed already, as a regression check. All pass now.
    One as-built delta, from the plan's first risk: the router refused `{token}` beside
    `DELETE /invitations/{invitation}` ("Insertion failed due to conflict"), so the
    acceptance routes use `{invitation}` and read it as `Params<String>`, with a comment
    in `web.rs`. `route:list` shows `GET` and `POST /invitations/{invitation}` for
    `invitation_acceptances`, and the guard test shows `/invitations/create` still
    reaches the admin form. A dead link is a bare 404 until task 2. `cargo test` passes
    282, 4 new; `clippy`, `fmt --check` and `types:check` are clean.

- [ ] **2. Refuse dead links and bad input**
  - Write the tests for used, expired, revoked and unknown links and for bad input, and
    see the ones that need new code fail.
  - Add the 404 message and the lock in `find_pending`, per approach 2.
  - Check in the built-in browser as a guest, at 375 px and 1280 px, light and dark:
    issue a link as the seeded admin, open it signed out, try a short password, accept,
    land on the dashboard, then open the link again.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-239): refuse dead links and weak passwords`.

- [ ] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-239): record the as-built acceptance`.

- [ ] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/invite-a-user`, stacked on #36.
  - Move CQR-239 to In Review and link the PR.
  - Commit: `docs(CQR-239): hand off the cycle`.
