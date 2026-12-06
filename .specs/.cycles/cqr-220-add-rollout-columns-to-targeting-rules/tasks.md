# Tasks: Add rollout columns to targeting_rules

CQR-220. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/add-rollout-columns-to-targeting-rules`, cut from `origin/main`. One commit
per task, with its checkbox update in the same commit.

- [x] **1. Add the rollout columns and model fields**
  - Move CQR-220 to In Progress in Linear when this task starts.
  - Write the tests of approach 3 and see them fail to compile.
  - Generate the migration and fill it per approach 1. Add the fields and the factory
    state per approach 2.
  - Run `laravel migrate` on the local database.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-220): add rollout columns to targeting_rules`.
  - Result, 2026-12-06: CQR-220 moved to In Progress. The 5 tests of approach 3 in
    `tests/targeting_rules.rs` failed to compile first: no `rollout_percentage` or
    `hash_attribute` field, no `rollout` state. The migration is
    `2026_12_06_151120_add_rollout_to_targeting_rules_table.rs`. Neither risk
    happened: `#[default]` works on the `String` column, and the state takes a plain
    `i32` for the `Option<i32>`. The Podman machine was stopped, so it and its
    `postgres` container were started first. `cargo test` passes 139. `clippy` and
    `fmt --check` are clean. `laravel migrate` ran the migration on the local
    database.

- [ ] **2. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`.
  - Feature 3's PRs #11 to #17 merged since its cycles closed, so its "in review" lines
    become merged.
  - Commit: `docs(CQR-220): record the as-built rollout columns`.

- [ ] **3. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-220 to In Review and link the PR.
  - Commit: `docs(CQR-220): hand off the cycle`.
