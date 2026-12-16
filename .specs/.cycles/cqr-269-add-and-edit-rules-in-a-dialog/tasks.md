# Tasks: Add and edit rules in a dialog

CQR-269. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `feat/rule-dialog`, cut from `feat/default-value-on-the-flag-page`. One commit per
task, with its checkbox update in the same commit.

- [x] **1. Send the flag page every saved group**
  - Change the saved groups test. See it fail, then build approach 1.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-269): send the flag page every saved group`.
  - Result, 2026-12-16: the changed test failed first, then passed. All seven gates pass, with
    507 cargo tests and 394 Vitest.
- [ ] **2. Add and edit rules in a dialog**
  - Remove the two pages' tests, then build approach 2.
  - Check in the built-in browser at 375 px and 1280 px, light and dark, as the seeded
    viewer, editor and admin: add, edit and delete with and without a draft, an error, every
    attribute type, focus, and twenty conditions at the phone width.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-269): add and edit rules in a dialog`.
- [ ] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `roadmap.md`, `.specs/README.md`, `features/admin-ui/README.md`,
    `features/admin-ui/redesign.md` and `.cycles/README.md`.
  - Commit: `docs(CQR-269): record the as-built rule dialog`.
- [ ] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/default-value-on-the-flag-page`, stacked on
    #67.
  - Move CQR-269 to In Review and link the PR.
  - Commit: `docs(CQR-269): hand off the cycle`.
