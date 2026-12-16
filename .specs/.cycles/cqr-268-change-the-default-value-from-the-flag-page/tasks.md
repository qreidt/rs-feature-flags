# Tasks: Change the default value from the flag page

CQR-268. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `feat/default-value-on-the-flag-page`, cut from `feat/rules-as-cards`. One commit per
task, with its checkbox update in the same commit.

- [x] **1. Change the default value on the Overview**
  - Write the new route's tests. See them fail, then build approach 1.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-268): change the default value on the overview`.
  - Result, 2026-12-16: the three new flag tests and the two role tests failed first, then
    passed. All seven gates pass, with 508 cargo tests and 394 Vitest.
- [ ] **2. Take it off the details form**
  - Change the tests that send a default value to `PUT /flags/{flag}`. See them fail, then
    build approach 2.
  - Check both in the built-in browser at 375 px and 1280 px, light and dark, as the seeded
    viewer, editor and admin: the four types, an error, and the details with no draft.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-268): take the default value off the details form`.
- [ ] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `roadmap.md`, `.specs/README.md`, `features/admin-ui/README.md`,
    `features/admin-ui/redesign.md`, `.cycles/README.md` and `product.md`.
  - Commit: `docs(CQR-268): record the as-built default value`.
- [ ] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/rules-as-cards`, stacked on #66.
  - Move CQR-268 to In Review and link the PR.
  - Commit: `docs(CQR-268): hand off the cycle`.
