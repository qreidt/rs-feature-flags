# Tasks: The environments table and the Environment model

CQR-208. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/add-the-environments-table-and-environment-model`, cut from `main`. One
commit per task, with its checkbox update in the same commit.

- [x] **1. Add the environments table and the Environment model**
  - Move CQR-208 to In Progress in Linear when this task starts.
  - Generate the migration and fill it per approach 1.
  - Add `src/models/environment.rs` per approach 2, and re-export it.
  - Add `tests/environments.rs` with the factory and unique-key rows of approach 4.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-208): add the environments table and Environment model`.
  - Result, 2026-12-05: CQR-208 moved to In Progress. The migration is
    `2026_12_05_152741_create_environments_table.rs`. The model and factory compiled as
    sketched. The first test run found PostgreSQL down: it runs in the Podman machine
    (`podman-machine-default`, container `postgres`, port 5432), which came back up
    after a restart. `tests/environments.rs` has 2 tests. `cargo test` passes 56.
    `clippy` and `fmt --check` are clean.

- [x] **2. Seed development, staging and production**
  - Add the `environments` seeder per approach 3 and call it from `database`.
  - Add the seeder row of approach 4.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-208): seed development, staging and production`.
  - Result, 2026-12-05: as planned. `app.seed(seeders::environments)` works from a
    test, and the ids come out in the listed order. On the local database,
    `laravel migrate` ran all 5 migrations (it had none yet) and
    `laravel db:seed environments` added `development`, `staging` and `production`, in
    that order. `cargo test` passes 57, 3 of them in `tests/environments.rs`. `clippy`
    and `fmt --check` are clean.

- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`: the `environments` table and `Environment` under Data, the
    seeder, and the test count.
  - `roadmap.md`: list the five feature 2 tickets, CQR-208 to CQR-212, and mark CQR-208
    in review.
  - `.specs/README.md`: refresh the current status.
  - `.cycles/README.md`: add this cycle.
  - `plan.md`: record each as-built delta.
  - Commit: `docs(CQR-208): record the as-built environments table`.
  - Result, 2026-12-05: done. Feature 1's five PRs were merged into `main` before this
    cycle, so the docs now mark CQR-203 to CQR-207 done or merged, and
    `architecture.md` swaps the stale "no git remote and no CI" gap for a note that
    `.github/workflows/ci.yml` runs the gates on every PR. `product.md` and the admin UI
    ticket table follow. plan.md has 3 as-built notes.

- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-208 to In Review and link the PR.
  - Record the PR here.
  - Commit: `docs(CQR-208): hand off the cycle`.
  - Result, 2026-12-05: pushed and opened
    [PR #6](https://github.com/qreidt/rs-feature-flags/pull/6) against `main`. CQR-208 is
    In Review in Linear with the PR linked. Before the PR, the four frontend gates ran
    too and pass, so all seven are green.
