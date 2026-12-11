# Tasks: Add the projects table and Project model

CQR-240. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/add-the-projects-table`, cut from `feat/accept-an-invitation`. One commit
per task, with its checkbox update in the same commit.

- [x] **1. Store projects and a flag's project**
  - Move CQR-240 to In Progress in Linear when this task starts.
  - Write the model tests of approach 4, all but the seeder ones, and see them fail.
  - Add both migrations, `Project`, `ProjectFactory` and `Flag::project`, per approaches
    1 and 2. Run the migrations locally.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-240): add projects and a flag's project`.
  - Result, 2026-12-09: CQR-240 moved to In Progress. Six tests in `tests/projects.rs`
    failed first, to compile, then passed: the factory's slug key, name and
    description, unique keys, a flag with no project, both relationships loading,
    unloaded relationships out of the JSON with `project_id` in it, and a project with
    a flag refusing its delete while an empty one deletes. Built as planned; the plan's
    `constrained()` risk didn't happen, and the local `flags` table shows
    `flags_project_id_foreign` referencing `projects(id)`. The route key isn't tested
    here: no route binds a project until CQR-241. `cargo test` passes 291, 6 new, so
    no existing test minded `project_id` in a flag's JSON. `clippy` and `fmt --check`
    are clean.

- [x] **2. Seed the checkout project**
  - Write the two seeder tests and see them fail.
  - Add the `projects` seeder and give `checkout-redesign` its project, per approach 3.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-240): seed the checkout project`.
  - Result, 2026-12-09: both seeder tests failed first, to compile, since
    `seeders::projects` didn't exist, then passed: `checkout` holds only
    `checkout-redesign`, with its name and description, and the `flags` seeder alone
    leaves it without a project. Built as planned. Locally, `laravel db:seed projects`
    added `checkout`, and one `UPDATE` put the existing `checkout-redesign` in it, as
    the seeder would. Gates: `cargo test` 293 (8 new in all), `clippy` and
    `fmt --check` clean, `types:check`, `check`, `npm test` 555 and `build` pass.

- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`.
  - Commit: `docs(CQR-240): record the as-built projects table`.
  - Result, 2026-12-09: `architecture.md` has CQR-240 under Data (the table, the
    foreign key, both models, the factory and the seeders) and the 8 tests in the
    `cargo test` row, 293 in all. `product.md`, the status in `.specs/README.md` and
    `roadmap.md` (implemented) say a flag may belong to a project, with no page yet.
    `.cycles/README.md` records the cycle. No `features/admin-ui/README.md` change:
    nothing on a page moved.

- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/accept-an-invitation`, stacked on #37.
  - Move CQR-240 to In Review and link the PR.
  - Commit: `docs(CQR-240): hand off the cycle`.
  - Result, 2026-12-09: PR #38 against `feat/accept-an-invitation`, stacked on #37.
    CQR-240 is In Review with the PR linked. `roadmap.md` and `.cycles/README.md` name
    the PR.
