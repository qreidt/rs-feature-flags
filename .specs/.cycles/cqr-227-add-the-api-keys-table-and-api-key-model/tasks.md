# Tasks: Add the api_keys table and ApiKey model

CQR-227. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/add-the-api-keys-table-and-api-key-model`, cut from
`feat/load-flags-in-the-sdk-client`. One commit per task, with its checkbox update in the
same commit.

- [x] **1. Add the api_keys table and ApiKey model**
  - Move CQR-227 to In Progress in Linear when this task starts.
  - Write the tests of approach 3 and see them fail to compile.
  - `cargo add sha2 hex`. Generate the migration and fill it per approach 1. Add the
    model and factory per approach 2.
  - Run `laravel migrate` on the local database.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-227): add the api_keys table and ApiKey model`.
  - Result, 2026-12-06: CQR-227 moved to In Progress. The 9 tests of approach 3 in
    `tests/api_keys.rs` failed to compile first: no `ApiKey`, `sha2` or `hex`. `cargo
    add` pinned `sha2 = "0.11"` and `hex = "0.4"`, written in the short form the other
    dependencies use. The migration is `2026_12_06_204706_create_api_keys_table.rs`.
    Neither risk happened. The first one never came up: `issue` and the factory share
    three small helpers, `new_secret`, `prefix` and `hash`, and `prefix` returns an
    owned `String`. `first_where` on `secret_hash` works with `#[serde(skip)]` on it.
    `cargo test` passes 211, 9 of them new. `clippy` and `fmt --check` are clean.
    `laravel migrate` ran the migration on the local database.

- [ ] **2. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`.
  - Commit: `docs(CQR-227): record the as-built api_keys table`.

- [ ] **3. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/load-flags-in-the-sdk-client`, stacked
    on #28.
  - Move CQR-227 to In Review and link the PR.
  - Commit: `docs(CQR-227): hand off the cycle`.
