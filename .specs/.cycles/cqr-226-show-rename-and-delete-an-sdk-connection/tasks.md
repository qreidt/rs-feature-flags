# Tasks: Show, rename and delete an SDK connection

CQR-226. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/show-rename-and-delete-an-sdk-connection`, stacked on
`feat/list-and-create-sdk-connections`. One commit per task, with its checkbox update in
the same commit.

- [x] **1. Show, update and delete connections**
  - Move CQR-226 to In Progress in Linear when this task starts.
  - Write the tests of approach 3 and the two changed store tests, and see them fail.
  - Add the handlers, `EditSdkConnection`, the routes and `store`'s new redirect, per
    approach 1, with `Show.tsx` and `Edit.tsx` as headings only.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-226): show, update and delete SDK connections`.
  - Result, 2026-12-06: CQR-226 moved to In Progress. 8 new tests and the two
    changed store tests failed first, the store ones on the old redirect. "Unknown ids
    are not found" passed before the routes existed, as the fallback 404s, and still
    covers them after. The risk didn't happen: `load` takes the `belongs_to`. The
    first store test reads the new id before checking the redirect. Clippy asked for
    `format!(..)` without a borrow as a generic argument. `cargo test` passes 182.
    `clippy` and `fmt --check` are clean.

- [x] **2. Build the connection page and the edit form**
  - Finish both pages and link the list rows, per approach 2.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-226): build the SDK connection page and edit form`.
  - Result, 2026-12-06: as planned. The edit form's back link names the connection
    and returns to its page. `vp check` reflowed the pages. All seven gates pass:
    `cargo test` 182, `npm test` 57 plus the worktree copy's 24, and `clippy`,
    `fmt --check`, `types:check`, `check` and `build` clean.

- [x] **3. Check it in the browser**
  - Walk through approach 4.
  - Record anything that differs from the plan as an as-built note in `plan.md`.
  - Commit: `docs(CQR-226): record the browser check`.
  - Result, 2026-12-06, in the built-in browser on `http://localhost:8000`, the 04
    session's dev server after nodemon rebuilt it, as `test@example.com`. The
    restart dropped the in-memory session, so the sign-in used Remember me. With
    `navigator.clipboard` stubbed to record, since the pane denies it: Copy in the
    linked "Example web app" row wrote its key, read "Copied" and stayed on the list,
    so `relative` keeps it above the row link. The row opens
    `/sdk-connections/1` with the name, the `development` badge, the key, Copy and the
    public-key note, and Copy there wrote the key too. The edit form shows the
    environment and key as disabled fields. Renaming "iOS app" to "iPhone app" landed
    on its page with the same key and environment. Delete opened "Delete iPhone app?"
    with the warning, and confirming returned to the list without it. Creating
    "Android app" on `staging` landed on `/sdk-connections/3`. Light and dark read
    well. The only console errors were from earlier loads: the pre-fix clipboard
    rejection and a reset during the restart. No as-built delta.

- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `features/admin-ui/README.md`, `product.md`, `roadmap.md`,
    `.specs/README.md` and `.cycles/README.md`.
  - Commit: `docs(CQR-226): record the as-built SDK connection page`.
  - Result, 2026-12-06: `architecture.md` adds `show`, `edit`, `update` and `destroy`
    and both pages to the CQR-225 block and counts 182 tests.
    `features/admin-ui/README.md` describes the page, the edit form and the dialog,
    and the copy button's `relative` in a linked row. `product.md` adds the page,
    rename and delete to feature 5. `roadmap.md` marks CQR-226 implemented,
    `README.md` adds it and moves the build status to this branch, and
    `.cycles/README.md` gains this cycle.

- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/list-and-create-sdk-connections`,
    stacked on #23.
  - Move CQR-226 to In Review and link the PR.
  - Commit: `docs(CQR-226): hand off the cycle`.
  - Result, 2026-12-06: PR #24,
    https://github.com/qreidt/rs-feature-flags/pull/24, against
    `feat/list-and-create-sdk-connections`, stacked on #23. CQR-226 is In Review with
    the PR linked. `roadmap.md` and `.cycles/README.md` record the PR.
