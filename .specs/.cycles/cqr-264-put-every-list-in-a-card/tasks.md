# Tasks: Put every list in a card

CQR-264. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `feat/lists-in-cards`, cut from `feat/group-sidebar-and-top-bar`. One commit per
task, with its checkbox update in the same commit.

- [ ] **1. Put the nine lists in cards under a shared header**
  - Add `components/card.tsx` and `components/page-header.tsx`, and use them on the nine
    pages.
  - Check in the built-in browser at 375 px and 1280 px, light and dark, as the seeded
    viewer, editor and admin.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-264): put every list in a card`.
- [ ] **2. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `roadmap.md`, `.specs/README.md`, `features/admin-ui/README.md`,
    `features/admin-ui/redesign.md` and `.cycles/README.md`.
  - Commit: `docs(CQR-264): record the as-built lists`.
- [ ] **3. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/group-sidebar-and-top-bar`, stacked on #62.
  - Move CQR-264 to In Review and link the PR.
  - Commit: `docs(CQR-264): hand off the cycle`.
