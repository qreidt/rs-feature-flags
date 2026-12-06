# Tasks: Add the api_keys table and ApiKey model

CQR-227. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/add-the-api-keys-table-and-api-key-model`, cut from
`feat/load-flags-in-the-sdk-client`. One commit per task, with its checkbox update in the
same commit.

- [ ] **1. Add the api_keys table and ApiKey model**
  - Move CQR-227 to In Progress in Linear when this task starts.
  - Write the tests of approach 3 and see them fail to compile.
  - `cargo add sha2 hex`. Generate the migration and fill it per approach 1. Add the
    model and factory per approach 2.
  - Run `laravel migrate` on the local database.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-227): add the api_keys table and ApiKey model`.

- [ ] **2. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`.
  - Commit: `docs(CQR-227): record the as-built api_keys table`.

- [ ] **3. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/load-flags-in-the-sdk-client`, stacked
    on #28.
  - Move CQR-227 to In Review and link the PR.
  - Commit: `docs(CQR-227): hand off the cycle`.
