# Tasks: Review a draft in two columns

CQR-270. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `feat/two-column-review`, cut from `feat/rule-dialog`. One commit per task, with its
checkbox update in the same commit.

- [ ] **1. Show what differs in each change**
  - Write the tests of approach 1. See them fail, then build it.
  - Check all seven kinds of change in the built-in browser, on the review and on a past
    revision.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-270): show what differs in each change`.
- [ ] **2. Publish from a second column**
  - Write the tests of approach 2. See them fail, then build it.
  - Check at 375 px and 1280 px, light and dark, as the seeded viewer, editor and admin: a
    draft the editor can't publish, an empty draft, and a publish.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-270): publish from a second column`.
- [ ] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `roadmap.md`, `.specs/README.md`, `features/admin-ui/README.md`,
    `features/admin-ui/redesign.md` and `.cycles/README.md`.
  - Commit: `docs(CQR-270): record the as-built review`.
- [ ] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/rule-dialog`, stacked on #68.
  - Move CQR-270 to In Review and link the PR.
  - Commit: `docs(CQR-270): hand off the cycle`.
