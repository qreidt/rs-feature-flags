# Tasks: Add the sdk_connections table and SdkConnection model

CQR-224. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/add-the-sdk-connections-table-and-sdk-connection-model`, cut from
`feat/change-a-rollouts-percentage-from-the-flag-page`. One commit per task, with its
checkbox update in the same commit.

- [x] **1. Add the sdk_connections table and SdkConnection model**
  - Move CQR-224 to In Progress in Linear when this task starts.
  - Write the tests of approach 3 and see them fail to compile.
  - Generate the migration and fill it per approach 1. Add the model, the hook, the
    factory and `Environment::sdk_connections` per approach 2.
  - Run `laravel migrate` on the local database.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-224): add the sdk_connections table and SdkConnection model`.
  - Result, 2026-12-06: CQR-224 moved to In Progress. The 7 tests of approach 3 in
    `tests/sdk_connections.rs` failed to compile first: no `SdkConnection` and no
    `Environment::sdk_connections`. The migration is
    `2026_12_06_161522_create_sdk_connections_table.rs`. Neither risk happened:
    `Draft::set` takes the `String`, and `create!` without `client_key` compiles on a
    `#[model(hooks)]` model, so the factory needs no `..`. `cargo test` passes 165.
    `clippy` and `fmt --check` are clean. `laravel migrate` ran the migration on the
    local database.

- [ ] **2. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`.
  - Commit: `docs(CQR-224): record the as-built sdk_connections table`.

- [ ] **3. Open the PR and update Linear**
  - Push the branch and open a PR against
    `feat/change-a-rollouts-percentage-from-the-flag-page`, stacked on #21.
  - Move CQR-224 to In Review and link the PR.
  - Commit: `docs(CQR-224): hand off the cycle`.
