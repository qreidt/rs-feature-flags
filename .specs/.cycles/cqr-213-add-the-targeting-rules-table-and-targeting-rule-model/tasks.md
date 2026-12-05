# Tasks: Add the targeting_rules table and TargetingRule model

CQR-213. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/add-the-targeting-rules-table-and-targeting-rule-model`, cut from `main`.
One commit per task, with its checkbox update in the same commit.

- [ ] **1. Add the targeting_rules table and the TargetingRule model**
  - Move CQR-213 to In Progress in Linear when this task starts.
  - Generate the migration and fill it per approach 1. Add the model, `Condition`,
    `Operator`, the factory and `FlagEnvironment::targeting_rules` per approaches 2
    and 3.
  - Add `tests/targeting_rules.rs` per approach 4.
  - Run `laravel migrate` on the local database.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-213): add the targeting_rules table and TargetingRule model`.

- [ ] **2. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`.
  - Commit: `docs(CQR-213): record the as-built targeting_rules table`.

- [ ] **3. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-213 to In Review and link the PR.
  - Commit: `docs(CQR-213): hand off the cycle`.
