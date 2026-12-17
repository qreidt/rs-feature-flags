# Tasks: Put every list in a card

CQR-264. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `feat/lists-in-cards`, cut from `feat/group-sidebar-and-top-bar`. One commit per
task, with its checkbox update in the same commit.

- [x] **1. Put the nine lists in cards under a shared header**
  - Add `components/card.tsx` and `components/page-header.tsx`, and use them on the nine
    pages.
  - Check in the built-in browser at 375 px and 1280 px, light and dark, as the seeded
    viewer, editor and admin.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-264): put every list in a card`.
  - Result, 2026-12-16: built per approaches 1 to 3. Browser check against `npm run dev`,
    with a temporary webhook, invitation and archived attribute, removed after: at 375 no
    page scrolls sideways and each of the 10 tables scrolls inside its card, from 475 to
    976 px of table in 327; at 1280 the nine lists in light, and Saved groups and Users in
    dark; the create buttons per role, none for the viewer, three for the editor, all for
    the admin. All seven gates pass: `cargo test` 498, `npm test` 345 in the repo.
- [x] **2. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `roadmap.md`, `.specs/README.md`, `features/admin-ui/README.md`,
    `features/admin-ui/redesign.md` and `.cycles/README.md`.
  - Commit: `docs(CQR-264): record the as-built lists`.
  - Result, 2026-12-16: `architecture.md` gains the CQR-264 block; `roadmap.md` and
    `.specs/README.md` the Redesign sentence and status; `features/admin-ui/README.md` the
    cards decision; `redesign.md` this ticket's as-built notes; `.cycles/README.md` this
    cycle's entry.
- [x] **3. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/group-sidebar-and-top-bar`, stacked on #62.
  - Move CQR-264 to In Review and link the PR.
  - Commit: `docs(CQR-264): hand off the cycle`.
  - Result, 2026-12-16: pushed `feat/lists-in-cards` and opened
    [#63](https://github.com/qreidt/rs-feature-flags/pull/63) against
    `feat/group-sidebar-and-top-bar`, stacked on #62. CQR-264 is In Review with the PR
    linked. CQR-265 branches from here.
