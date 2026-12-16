# Tasks: Review a draft in two columns

CQR-270. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `feat/two-column-review`, cut from `feat/rule-dialog`. One commit per task, with its
checkbox update in the same commit.

- [x] **1. Show what differs in each change**
  - Write the tests of approach 1. See them fail, then build it.
  - Check all seven kinds of change in the built-in browser, on the review and on a past
    revision.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-270): show what differs in each change`.
  - Result, 2026-12-16: the new tests failed first, then passed. All seven gates pass, with
    503 cargo tests and 416 Vitest.
  - Checked in the built-in browser as an admin, on one draft with all seven kinds of change:
    a list of 100 IDs with two removed and two added, a description on its own, a rollout that
    grows and one that shrinks, and both kinds of group. At 1280 px light and dark, and at
    375 px light. A past revision's page at 1280 px dark.
  - Fixed after task 3: the rule on `Change::Rollout` also went out in `flags.published`
    webhooks. Writing the PR turned it up. The body is as it was before, with a test that
    failed first. All seven gates pass, with 505 cargo tests and 419 Vitest.
- [x] **2. Publish from a second column**
  - Write the tests of approach 2. See them fail, then build it.
  - Check at 375 px and 1280 px, light and dark, as the seeded viewer, editor and admin: a
    draft the editor can't publish, an empty draft, and a publish.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-270): publish from a second column`.
  - Result, 2026-12-16: the new tests failed first, then passed. All seven gates pass, with
    504 cargo tests and 419 Vitest.
  - Checked in the built-in browser. As an admin, at 1280 px light and 375 px dark: the panel
    stays in view beside a long review, and on the phone it's between the changes and the
    activity. As an editor, at 1280 px and 375 px light: the reason and a disabled Publish for
    production, a draft that reaches no environment, a refused comment, a publish, and an
    empty draft. As a viewer, at 1280 px dark: no panel, and the changes take the full width.
- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `roadmap.md`, `.specs/README.md`, `features/admin-ui/README.md`,
    `features/admin-ui/redesign.md` and `.cycles/README.md`.
  - Commit: `docs(CQR-270): record the as-built review`.
  - Result, 2026-12-16: updated the six files.
- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/rule-dialog`, stacked on #68.
  - Move CQR-270 to In Review and link the PR.
  - Commit: `docs(CQR-270): hand off the cycle`.
  - Result, 2026-12-16: [PR #69](https://github.com/qreidt/rs-feature-flags/pull/69) against
    `feat/rule-dialog`. CQR-270 is In Review with the PR linked. Merging is the user's call.
