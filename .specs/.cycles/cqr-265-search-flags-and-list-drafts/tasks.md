# Tasks: Search flags and list the ones with drafts

CQR-265. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `feat/search-flags`, cut from `feat/lists-in-cards`. One commit per task, with its
checkbox update in the same commit.

- [x] **1. Keep a list's filters when paging**
  - Write `lib/paginator.test.ts` and see it fail, then link by the server's queries.
  - Done when: `npm test`, `npm run types:check` and `npm run check` pass.
  - Commit: `fix(CQR-265): keep a list's filters when paging`.
  - Result, 2026-12-16: `lib/paginator.test.ts`, 2 tests, failed on the missing module, then
    passed. The server's links for `/audit-log?user=1` read `?user=1&page=1` in the page
    data, while the paginator linked to `?page=N`. `PaginatorData` gains `prev_page_url` and
    `next_page_url`, and a gap is a link with no URL. The browser check is with task 3, on a
    list long enough to page.
- [x] **2. Filter flags by key and by open draft**
  - Write the four tests in `tests/flags.rs` and see them fail.
  - Build approach 2.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-265): filter flags by key and by open draft`.
  - Result, 2026-12-16: the four tests failed first, then passed. Built per approach 2, with
    `FlagFilter::matching` and `FlagFilter::drafts` returning a `Builder<Flag>` that the list
    and `FlagCounts` share. The rule count test replaces the one for the environment badges.
    `cargo test` 501, `clippy` and `fmt` clean.
- [x] **3. Lay out the flag list**
  - Write the `activeRules` and `flagsHref` tests and see them fail.
  - Build approach 3.
  - Check in the built-in browser at 375 px and 1280 px, light and dark, as the seeded
    viewer, editor and admin.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-265): search the flag list and show its drafts`.
  - Result, 2026-12-16: `activeRules` and `flagsHref` tests failed first, then passed. All
    seven gates pass, with 501 cargo tests and 354 Vitest. Checked in the built-in browser at
    1280 px and 375 px, light and dark. The search keeps its focus while typing and adds no
    history entry. "Show all flags" clears every filter. A JSON flag's Default is blank. A
    viewer gets no Create flag.
  - Paging was checked with the page size set to 1 for the check, since the development data
    has two flags: page 2 of `?project=checkout` kept the project. A draft opened from the
    flag page appeared under Drafts, and left it when discarded.
- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `roadmap.md`, `.specs/README.md`, `features/admin-ui/README.md`,
    `features/admin-ui/redesign.md` and `.cycles/README.md`.
  - Commit: `docs(CQR-265): record the as-built flag list`.
  - Result, 2026-12-16: updated the six files, and `product.md`, which said the list
    shows where each flag is on.
- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/lists-in-cards`, stacked on #63.
  - Move CQR-265 to In Review and link the PR.
  - Commit: `docs(CQR-265): hand off the cycle`.
  - Result, 2026-12-16: [PR #64](https://github.com/qreidt/rs-feature-flags/pull/64) against
    `feat/lists-in-cards`. CQR-265 is In Review with the PR linked. Merging is the user's call.
