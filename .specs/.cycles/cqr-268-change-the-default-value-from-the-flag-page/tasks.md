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
- [x] **2. Take it off the details form**
  - Change the tests that send a default value to `PUT /flags/{flag}`. See them fail, then
    build approach 2.
  - Check both in the built-in browser at 375 px and 1280 px, light and dark, as the seeded
    viewer, editor and admin: the four types, an error, and the details with no draft.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-268): take the default value off the details form`.
  - Result, 2026-12-16: seven changed tests failed first, then passed. The webhook deliveries
    test also used the old way in, which the gates caught. `the_stored_type_decides_the_default_value`
    went, since task 1's test of the new route covers it. All seven gates pass, with 507 cargo
    tests and 394 Vitest.
  - Checked in the built-in browser at 1280 px, light and dark, and 375 px, dark. As an admin:
    the boolean select, the JSON dialog with an error and its text kept, the number dialog
    with an unchanged value, and the details form, with no draft after either. As an editor: a
    string. As a viewer: the value alone, and a 403 from the route.
- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `roadmap.md`, `.specs/README.md`, `features/admin-ui/README.md`,
    `features/admin-ui/redesign.md`, `.cycles/README.md` and `product.md`.
  - Commit: `docs(CQR-268): record the as-built default value`.
  - Result, 2026-12-16: updated the seven files.
- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/rules-as-cards`, stacked on #66.
  - Move CQR-268 to In Review and link the PR.
  - Commit: `docs(CQR-268): hand off the cycle`.
  - Result, 2026-12-16: [PR #67](https://github.com/qreidt/rs-feature-flags/pull/67) against
    `feat/rules-as-cards`. CQR-268 is In Review with the PR linked. Merging is the user's
    call.
