# Tasks: Give the flag page four tabs

CQR-266. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `feat/flag-page-tabs`, cut from `feat/search-flags`. One commit per task, with its
checkbox update in the same commit.

- [x] **1. Share one header between Overview and History**
  - Write `lib/flag-tabs.test.ts`, the header and `?view=live` tests, and move the recent
    events test to the history. See them fail, then build approach 1.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-266): share one header between a flag's pages`.
  - Result, 2026-12-16: the `flagTabs`, header, `?view=live` and recent events tests failed
    first, then passed. `?view=live` is a `viewing` step on `Header`, so History and the
    revision page don't pass a view. The flag's project moved from `flag` to `header`, and
    `flag.project` left the TypeScript type. All seven gates pass, with 503 cargo tests and
    358 Vitest. Both pages looked at in the browser with and without a draft.
- [x] **2. Review the draft on its own tab**
  - Move the review tests to `/draft` and add the empty one. See them fail, then build
    approach 2.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-266): review a draft at /flags/{flag}/draft`.
  - Result, 2026-12-16: five Rust tests and five `flagTabs` rows failed first, then passed.
    `Flags/Draft` takes the publish form, and `components/revision-changes.tsx` the list of
    changes. The review has no `base`, since an open draft's base is always the live
    revision, which the header names. All seven gates pass, with 504 cargo tests and 362
    Vitest. The browser check is with task 3.
- [x] **3. Test attributes on their own tab**
  - Change the evaluation tests first. See them fail, then build approach 3.
  - Check all four tabs in the built-in browser at 375 px and 1280 px, light and dark, as
    the seeded viewer, editor and admin: publish, discard, restore, delete and `?view=live`.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-266): test attributes on their own tab`.
  - Result, 2026-12-16: four Rust tests and three `flagTabs` rows failed first, then passed.
    `rules_go_out_under_their_origin_ids` reads `revision` in place of `live`, since
    evaluating lands on Test. `revisionPage` says where the picker leads from each tab.
    All seven gates pass, with 505 cargo tests and 367 Vitest.
  - Checked in the built-in browser at 1280 px and 375 px, light and dark. As an admin: the
    live view has no switches and follows to Test; attributes typed there stay when the
    revision changes, and the results go; publish, restore, the old draft URL and Delete
    from the menu. As an editor: Discard from History. As a viewer: no tab offers a write,
    and no page scrolls sideways at 375 px. On a phone the tabs scroll without a bar.
- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `roadmap.md`, `.specs/README.md`, `features/admin-ui/README.md`,
    `features/admin-ui/redesign.md`, `.cycles/README.md`, and `product.md` if it names the
    moved pages.
  - Commit: `docs(CQR-266): record the as-built tabs`.
  - Result, 2026-12-16: updated the six files, and `product.md`, which placed Test attributes
    and the Live tab on the flag page.
- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/search-flags`, stacked on #64.
  - Move CQR-266 to In Review and link the PR.
  - Commit: `docs(CQR-266): hand off the cycle`.
  - Result, 2026-12-16: [PR #65](https://github.com/qreidt/rs-feature-flags/pull/65) against
    `feat/search-flags`. CQR-266 is In Review with the PR linked. Merging is the user's call.
