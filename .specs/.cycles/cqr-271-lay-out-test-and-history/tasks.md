# Tasks: Lay out Test and History

CQR-271. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `feat/test-and-history-layout`, cut from `feat/two-column-review`. One commit per
task, with its checkbox update in the same commit.

- [ ] **1. Show the test's results beside the attributes**
  - Build approach 1.
  - Check fields and JSON, with a schema and without one, an error, and the draft and the live
    revision.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-271): show the test's results beside the attributes`.
- [ ] **2. List the history beside the recent changes**
  - Build approach 2.
  - Check Review, Restore with and without an open draft, and a discarded revision, at 375 px
    and 1280 px, light and dark, as the seeded viewer, editor and admin.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-271): list the history beside the recent changes`.
- [ ] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `roadmap.md`, `.specs/README.md`, `features/admin-ui/README.md`,
    `features/admin-ui/redesign.md` and `.cycles/README.md`.
  - Commit: `docs(CQR-271): record the as-built Test and History tabs`.
- [ ] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/two-column-review`, stacked on #69.
  - Move CQR-271 to In Review and link the PR.
  - Commit: `docs(CQR-271): hand off the cycle`.
