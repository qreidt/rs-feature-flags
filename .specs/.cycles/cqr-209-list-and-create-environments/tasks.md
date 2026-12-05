# Tasks: List and create environments

CQR-209. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/list-and-create-environments`, stacked on
`feat/add-the-environments-table-and-environment-model`. One commit per task, with its
checkbox update in the same commit.

- [x] **1. List and store environments**
  - Move CQR-209 to In Progress in Linear when this task starts.
  - Add `environments::index`, `create` and `store`, `NewEnvironment` and the routes,
    per approaches 1 and 2.
  - Add `Environments/Index.tsx` and `Environments/Create.tsx` with their headings only,
    since the tests' `component(..)` checks need the files, then the tests of
    approach 4.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-209): list and store environments`.
  - Result, 2026-12-05: CQR-209 moved to In Progress. The sketches compiled as written:
    `create!(Environment { ..input })` needs no explicit field, so the plan's risk didn't
    happen. `tests/environments.rs` gains 7 tests, 10 in all. The 65-character key's
    message names the 64 limit. `cargo test` passes 64. `clippy` and `fmt --check` are
    clean.

- [x] **2. Build the list and the create form**
  - Add the `Environment` type and finish both pages, per approach 3.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-209): build the environments list and create form`.
  - Result, 2026-12-05: as planned. An empty description shows a dash in the list. All
    seven gates pass: `cargo test` 64, `npm test` 24, and `clippy`, `fmt --check`,
    `types:check`, `check` and `build` clean.

- [x] **3. Check it in a browser**
  - Walk through approach 5.
  - Record anything that differs from the plan as an as-built note in `plan.md`.
  - Commit: `docs(CQR-209): record the browser check`.
  - Result, 2026-12-05, in the built-in browser on `http://localhost:8000`, as
    `test@example.com`, after `laravel migrate:fresh --seed`: the sidebar's Environments
    opens the list with `development`, `staging` and `production` in that order, and
    the item is current there and on the form. `QA` shows the format message under the
    key and `create` the reserved one. `qa` with a description saves and lands on the
    list as the last row. Both pages read well in dark and light mode, and the console
    shows no errors. The empty state wasn't seen in the browser, since the seeded
    database has environments. A test covers its prop, and CQR-210's delete check can
    show it. No as-built delta.

- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `features/admin-ui/README.md`, `roadmap.md`, `.specs/README.md`
    and `.cycles/README.md`. The sidebar's Environments item leaves the known gaps.
  - Commit: `docs(CQR-209): record the as-built environments pages`.
  - Result, 2026-12-05: all five updated. The sidebar's Environments 404 leaves the
    known gaps in `architecture.md` and the admin UI spec.

- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against
    `feat/add-the-environments-table-and-environment-model`.
  - Move CQR-209 to In Review and link the PR.
  - Commit: `docs(CQR-209): hand off the cycle`.
  - Result, 2026-12-05: pushed and opened
    [PR #7](https://github.com/qreidt/rs-feature-flags/pull/7) against
    `feat/add-the-environments-table-and-environment-model`. CQR-209 is In Review in
    Linear with the PR linked.
