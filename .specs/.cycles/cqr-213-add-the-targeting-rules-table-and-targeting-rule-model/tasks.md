# Tasks: Add the targeting_rules table and TargetingRule model

CQR-213. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/add-the-targeting-rules-table-and-targeting-rule-model`, cut from `main`.
One commit per task, with its checkbox update in the same commit.

- [x] **1. Add the targeting_rules table and the TargetingRule model**
  - Move CQR-213 to In Progress in Linear when this task starts.
  - Generate the migration and fill it per approach 1. Add the model, `Condition`,
    `Operator`, the factory and `FlagEnvironment::targeting_rules` per approaches 2
    and 3.
  - Add `tests/targeting_rules.rs` per approach 4.
  - Run `laravel migrate` on the local database.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-213): add the targeting_rules table and TargetingRule model`.
  - Result, 2026-12-05: CQR-213 moved to In Progress. The migration is
    `2026_12_05_174623_create_targeting_rules_table.rs`. The model, `Condition`,
    `Operator`, the factory and `FlagEnvironment::targeting_rules` compiled as
    sketched, so neither risk happened: `Json<Vec<Condition>>` works bound to a
    variable in `create!`, and `integer` reads into `i32`. One addition:
    `Condition::new(attribute, operator, &[values])`, which the factory and tests use
    and the seeder will in CQR-215. `tests/targeting_rules.rs` has the 7 planned tests.
    `cargo test` passes 93. `clippy` and `fmt --check` are clean. `laravel migrate` on
    the local database made `targeting_rules_flag_environment_id_foreign` and
    `targeting_rules_flag_environment_id_position_index`.

- [x] **2. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`.
  - Commit: `docs(CQR-213): record the as-built targeting_rules table`.
  - Result, 2026-12-05: `architecture.md` replaces the Planned line with the
    `targeting_rules` data block and counts 93 tests. `product.md` describes rule
    storage under feature 3. `roadmap.md` gains a Feature 3 table. `.cycles/README.md`
    gains this cycle. Feature 2's PRs #6 to #10 merged since its cycles closed, so the
    "in review" lines across these files and `features/admin-ui/README.md` now say
    merged.

- [x] **3. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-213 to In Review and link the PR.
  - Commit: `docs(CQR-213): hand off the cycle`.
  - Result, 2026-12-05: pushed and opened
    [PR #11](https://github.com/qreidt/rs-feature-flags/pull/11) against `main`, the
    base of the feature 3 stack. CQR-213 is In Review with the PR linked. CQR-214 cuts
    its branch from this one.
