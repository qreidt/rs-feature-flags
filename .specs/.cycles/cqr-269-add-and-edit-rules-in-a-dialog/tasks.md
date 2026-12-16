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
- [x] **2. Add and edit rules in a dialog**
  - Remove the two pages' tests, then build approach 2.
  - Check in the built-in browser at 375 px and 1280 px, light and dark, as the seeded
    viewer, editor and admin: add, edit and delete with and without a draft, an error, every
    attribute type, focus, and twenty conditions at the phone width.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-269): add and edit rules in a dialog`.
  - Result, 2026-12-16: five tests of the two pages went, and the write tests beside them
    stayed. All seven gates pass, with 502 cargo tests and 394 Vitest.
  - Added on the way: a refused save moves the focus to the first field with an error. The
    save button is below the fields, so the error could be out of sight.
  - Checked in the built-in browser at 1280 px and 375 px, light and dark. As an editor: one
    rule with a string, a number, an enum, an identifier's group and a condition group; add,
    edit and delete with and without a draft; a refused number, percentage and JSON value;
    the slider with the arrow keys; Escape, Cancel and a save, each returning the focus; and
    twenty conditions at 375 px. As an admin: the dialog on a protected environment. As a
    viewer: no Add rule or Edit.
  - The old edit link is a 404. The old add link is a 405, because `/rules/{targeting_rule}`
    still takes PUT and DELETE.
- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `roadmap.md`, `.specs/README.md`, `features/admin-ui/README.md`,
    `features/admin-ui/redesign.md` and `.cycles/README.md`.
  - Commit: `docs(CQR-269): record the as-built rule dialog`.
  - Result, 2026-12-16: updated the six files.
- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/default-value-on-the-flag-page`, stacked on
    #67.
  - Move CQR-269 to In Review and link the PR.
  - Commit: `docs(CQR-269): hand off the cycle`.
  - Result, 2026-12-16: [PR #68](https://github.com/qreidt/rs-feature-flags/pull/68) against
    `feat/default-value-on-the-flag-page`. CQR-269 is In Review with the PR linked. Merging is
    the user's call.
