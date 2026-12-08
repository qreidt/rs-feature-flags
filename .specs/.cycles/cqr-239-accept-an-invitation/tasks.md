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

- [x] **2. Refuse dead links and bad input**
  - Write the tests for used, expired, revoked and unknown links and for bad input, and
    see the ones that need new code fail.
  - Add the 404 message and the lock in `find_pending`, per approach 2.
  - Check in the built-in browser as a guest, at 375 px and 1280 px, light and dark:
    issue a link as the seeded admin, open it signed out, try a short password, accept,
    land on the dashboard, then open the link again.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-239): refuse dead links and weak passwords`.
  - Result, 2026-12-07: three new tests. The used-link and expired, revoked and unknown
    tests failed first, on the message: the page read "Not Found". The bad-input test
    passed at once, since task 1 already declared the form's rules. All pass now. One
    as-built delta, from the plan's second risk: `abort_with` keeps its message only in
    JSON, and an HTML or Inertia 404 page shows the reason phrase. So the handler
    returns `NoLongerValid`, an error type deriving `Status` with `#[status(404)]` and
    the message as `#[error]`, and `src/app.rs` renders it on the `Error` page with its
    message, leaving JSON requests to the default, which already carries it.
    `find_pending` now takes `lock_for_update`, which no test covers: a race needs two
    connections. Browser check: the seeded admin issued an editor link for
    lia@example.com; opening it signed in went to the dashboard; signed out, the form
    showed at 375 px dark and 1280 px light, with "You were invited as an editor." and
    the email fixed; an 11-character password gave "Use at least 12 characters." with
    the name kept and both passwords cleared; a valid one landed on the dashboard as Lia
    Martins, with no Users link; signed out again, the link showed "404 This invitation
    link is no longer valid. Ask an admin for a new one." at both sizes, light only in
    dark mode, as the `Error` page always is. The throwaway account was removed through
    `/users` afterwards. Gates: `cargo test` 285 (3 new), `clippy` and `fmt --check`
    clean, `types:check`, `check`, `npm test` 555 and `build` pass.

- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-239): record the as-built acceptance`.
  - Result, 2026-12-07: `architecture.md` has CQR-239 under Auth (the handler, the
    `{invitation}` parameter, `NewAccount`, the transaction, the lock and
    `NoLongerValid` with its renderer), the 7 tests in the `cargo test` row, 285 in
    all, and its known gaps updated: the "links lead nowhere" gap is gone, the
    user-creation gap narrows to the first admin, who still has no way in outside the
    seeder, and the `Error` page gap notes dead links. `product.md`, the status in
    `.specs/README.md` and `roadmap.md` (implemented) say the invitee can accept.
    `features/admin-ui/README.md` records the page's copy, and `.cycles/README.md` the
    cycle with its two as-built deltas.

- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/invite-a-user`, stacked on #36.
  - Move CQR-239 to In Review and link the PR.
  - Commit: `docs(CQR-239): hand off the cycle`.
  - Result, 2026-12-07: PR #37 against `feat/invite-a-user`, stacked on #36. CQR-239 is
    In Review with the PR linked. `roadmap.md` and `.cycles/README.md` name the PR.
