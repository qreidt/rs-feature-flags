# Tasks: Browse past revisions and restore one

CQR-247. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/history-and-restore`, cut from `feat/review-and-publish`. One commit per
task, with its checkbox update in the same commit.

- [ ] **1. List a flag's revisions**
  - Move CQR-247 to In Progress in Linear when this task starts.
  - Write the `summarize` tests, the history test and the past-revision comparison
    test, and see them fail.
  - Add `base_of`, `summarize`, `flags::revisions::index` and its route,
    `Flags/Revisions/Index`, what the review page compares with, and the flag page's
    live revision link, per approaches 1 to 3 and 5.
  - Done when: the gates pass.
  - Commit: `feat(CQR-247): list a flag's revisions`.

- [ ] **2. Restore a past revision**
  - Write the restore tests and see them fail.
  - Add `revisions::restore`, `flags::revisions::restorations::store` and its route,
    and Restore on the review page, per approaches 4 and 5.
  - Check in the built-in browser as the seeded editor at 375 px and 1280 px, light
    and dark: the history, a past revision, Restore with and without a draft open, and
    the restored draft's review.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-247): restore a past revision`.

- [ ] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-247): record the as-built history and restore`.

- [ ] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/review-and-publish`, stacked on #45.
  - Move CQR-247 to In Review and link the PR.
  - Commit: `docs(CQR-247): hand off the cycle`.
