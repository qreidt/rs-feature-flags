# Tasks: Browse past revisions and restore one

CQR-247. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/history-and-restore`, cut from `feat/review-and-publish`. One commit per
task, with its checkbox update in the same commit.

- [x] **1. List a flag's revisions**
  - Move CQR-247 to In Progress in Linear when this task starts.
  - Write the `summarize` tests, the history test and the past-revision comparison
    test, and see them fail.
  - Add `base_of`, `summarize`, `flags::revisions::index` and its route,
    `Flags/Revisions/Index`, what the review page compares with, and the flag page's
    live revision link, per approaches 1 to 3 and 5.
  - Done when: the gates pass.
  - Commit: `feat(CQR-247): list a flag's revisions`.
  - Result, 2026-12-10: three `summarize` tests in `tests/revision_diff.rs` and two tests in `tests/flag_revisions.rs` (the history, and a past revision against its base) pass; the CQR-246 review test reads `base.number` now. The history sends lean rows (names, dates, comment, summary) rather than revisions with their rows. `Snapshot::first` gives revision 1 its comparison with nothing. `RevisionStatusBadge` takes any `{ id, status }`. 372 cargo tests pass, with all seven gates; the browser check comes with Restore in task 2.

- [x] **2. Restore a past revision**
  - Write the restore tests and see them fail.
  - Add `revisions::restore`, `flags::revisions::restorations::store` and its route,
    and Restore on the review page, per approaches 4 and 5.
  - Check in the built-in browser as the seeded editor at 375 px and 1280 px, light
    and dark: the history, a past revision, Restore with and without a draft open, and
    the restored draft's review.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-247): restore a past revision`.
  - Result, 2026-12-10: three restore tests in `tests/flag_revisions.rs` pass. `draft` and `restore` share `open_copy`, and `lock` takes the flag's row for both and for `publish`. The review page gets `restorable` and `open_draft`. Checked in the built-in browser as the seeded editor on the local database at 1280 px and 375 px, light and dark, with no sideways scroll: the flag page's "Live: revision 4" opened the history, which listed 4 to 1 with badges, people, the CQR-246 comment and summaries; revision 3 compared with revision 1, since 2 was discarded, and Restore opened draft 5 on its review against live 4; revision 1 then read "Discard the open draft first: revision 5"; Discard dropped draft 5, and both local payloads are as before the cycle. The check led to three fixes: the history's names, comments and summaries wrap so the table fits at 1280 px, revision 1 of a backfilled flag reads "Unknown" in the list, and the review page leaves out the name when there is none rather than saying someone was removed. 375 cargo tests and 170 npm tests pass, with all seven gates.

- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-247): record the as-built history and restore`.
  - Result, 2026-12-10: `architecture.md` has a CQR-247 block under Data, 375 cargo tests, and the CQR-246 gap about comparing with live replaced by one about discarded drafts. `product.md`, `roadmap.md` (CQR-246 in review as #45, CQR-247 built) and `.specs/README.md` describe the history and Restore. `.cycles/README.md` adds this cycle; `features/admin-ui/README.md` the history page and the live link.

- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/review-and-publish`, stacked on #45.
  - Move CQR-247 to In Review and link the PR.
  - Commit: `docs(CQR-247): hand off the cycle`.
  - Result, 2026-12-10: pushed `feat/history-and-restore` and opened
    [PR #46](https://github.com/qreidt/rs-feature-flags/pull/46) against
    `feat/review-and-publish`, stacked on #45. CQR-247 is In Review with the PR linked.
    Not merged.
