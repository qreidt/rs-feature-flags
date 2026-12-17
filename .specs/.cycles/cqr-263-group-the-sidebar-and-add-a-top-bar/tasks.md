# Tasks: Group the sidebar and add a top bar

CQR-263. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `feat/group-sidebar-and-top-bar`, cut from `main`. One commit per task, with its
checkbox update in the same commit.

- [x] **1. Group the sidebar**
  - Write `lib/navigation.test.ts` and see it fail.
  - Add `lib/navigation.ts` and read it from `AppLayout`, with a heading per group.
  - Done when: `npm test`, `npm run types:check` and `npm run check` pass.
  - Commit: `feat(CQR-263): group the sidebar`.
  - Result, 2026-12-16: `lib/navigation.test.ts`, 8 tests, failed on the missing module,
    then passed. Built per approach 1: an item's `also` names the other path it covers, so
    the invitation form now marks Users as current. The sidebar shows the four groups,
    still in the kit's layout. `npm test`, `types:check` and `check` pass.
- [x] **2. Add the top bar and breadcrumbs**
  - Add `layouts/app-frame.tsx`, `components/breadcrumbs.tsx` and `lib/crumbs.ts`, and move
    the account menu to the top bar.
  - Give each page its crumbs, and delete `BackLink` with its 23 uses.
  - Check in the built-in browser at 375 px and 1280 px, light and dark, as the seeded
    viewer, editor and admin.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-263): add a top bar with breadcrumbs`.
  - Result, 2026-12-16: built per approaches 2 and 3. As-built: below `sm` the trail shows
    only the page and its parent, since four levels don't fit beside the account button; a
    page that is a thing's only page, such as an environment's edit form, uses its name or
    key as the last crumb, for every role. The headings under a back link lost their top
    margin. Browser check against `npm run dev`: as admin, the crumbs and current sidebar
    item of 31 pages read from the page, each crumb but the last a link; at 1280 light and
    dark, the frame and the account menu with the name, email and Sign out; at 375 dark, a
    four-level trail, the menu opening the same groups and closing on a link, and no
    sideways scroll. As viewer and editor, no Webhooks or Users, and Admin with Audit log.
    A production SSR build rendered `/attributes/plan/edit` with its crumbs. All seven gates
    pass: `cargo test` 498, `npm test` 345 in the repo.
- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `roadmap.md`, `.specs/README.md`, `features/admin-ui/README.md`,
    `features/admin-ui/redesign.md` and `.cycles/README.md`. Record feature 11 as merged in
    #58 to #61.
  - Commit: `docs(CQR-263): record the as-built frame`.
  - Result, 2026-12-16: `architecture.md` gains the CQR-263 block at the end of Frontend
    structure; `product.md` counts features 1 to 11 as implemented; `roadmap.md` has the
    Redesign milestone and its nine tickets, with feature 11 done; `.specs/README.md` the
    same, the plan in its document map and the build status; `features/admin-ui/README.md`
    the shell, breadcrumbs and user menu decisions; `redesign.md` this ticket's as-built
    notes; `.cycles/README.md` this cycle's entry.
- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-263 to In Review and link the PR.
  - Commit: `docs(CQR-263): hand off the cycle`.
  - Result, 2026-12-16: pushed `feat/group-sidebar-and-top-bar` and opened
    [#62](https://github.com/qreidt/rs-feature-flags/pull/62) against `main`. CQR-263 is In
    Review with the PR linked. CQR-264 branches from here.
