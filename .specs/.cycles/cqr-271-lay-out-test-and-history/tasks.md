# Tasks: Lay out Test and History

CQR-271. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `feat/test-and-history-layout`, cut from `feat/two-column-review`. One commit per
task, with its checkbox update in the same commit.

- [x] **1. Show the test's results beside the attributes**
  - Build approach 1.
  - Check fields and JSON, with a schema and without one, an error, and the draft and the live
    revision.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-271): show the test's results beside the attributes`.
  - Result, 2026-12-17: all seven gates pass, with 505 cargo tests and 419 Vitest.
  - Added on the way: beside the results, the fields take one column from `xl` up and two
    again from `2xl`. Two columns in half the page left inputs out of line.
  - Checked in the built-in browser as an editor, at 1280 px light and 375 px dark: the fields,
    kept after Evaluate; Edit as JSON with a refused array, kept, then an object; the draft and
    the live revision; and a rule's description beside its number. The page without a schema
    was rendered in the browser by replacing its `attributes` prop with an empty list, since
    the seeded schema can't go without deleting it: the textarea evaluates too.
- [x] **2. List the history beside the recent changes**
  - Build approach 2.
  - Check Review, Restore with and without an open draft, and a discarded revision, at 375 px
    and 1280 px, light and dark, as the seeded viewer, editor and admin.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-271): list the history beside the recent changes`.
  - Result, 2026-12-17: all seven gates pass, with 505 cargo tests and 419 Vitest.
  - Checked in the built-in browser. As an editor at 1280 px light: Review on the draft, and
    Restore disabled with the note naming the open draft. After discarding that draft, Restore
    opened the new draft's review, from the list and from the revision's own page. A discarded
    revision's page has no Restore. At 375 px dark: the list, then Recent changes, with nothing
    wider than the screen. As a viewer at 1280 px dark: Review but no Restore or note, and Test
    still evaluates. As an admin at 375 px light: Restore enabled with no draft open.
- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `roadmap.md`, `.specs/README.md`, `features/admin-ui/README.md`,
    `features/admin-ui/redesign.md` and `.cycles/README.md`.
  - Commit: `docs(CQR-271): record the as-built Test and History tabs`.
  - Result, 2026-12-17: updated the six files.
- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/two-column-review`, stacked on #69.
  - Move CQR-271 to In Review and link the PR.
  - Commit: `docs(CQR-271): hand off the cycle`.
  - Result, 2026-12-17: [PR #70](https://github.com/qreidt/rs-feature-flags/pull/70) against
    `feat/two-column-review`. CQR-271 is In Review with the PR linked. Merging is the user's
    call.
