# Tasks: The flags table and the Flag model

CQR-203. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/add-the-flags-table-and-flag-model`. One commit per task, with its
checkbox update in the same commit.

- [ ] **1. Add the flags table and the Flag model**
  - Move CQR-203 to In Progress in Linear when this task starts.
  - Generate the migration and fill it per approach 1.
  - Add `src/models/flag.rs` with `Flag`, `ValueType` and `FlagFactory`, per approaches
    2 and 4, and re-export them.
  - Add `tests/flags.rs` with the factory and unique-key rows of approach 5.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-203): add the flags table and Flag model`.

- [ ] **2. Parse submitted values by type**
  - Add `ValueType::parse`, per approach 3.
  - Add the parse table to `tests/flags.rs`.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-203): parse submitted values by type`.

- [ ] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`: the `flags` table and `Flag` under Data, and the test count.
  - `roadmap.md`: list the five feature 1 tickets, CQR-203 to CQR-207, and mark CQR-203
    in review.
  - `.specs/README.md`: refresh the current status.
  - `.cycles/README.md`: add this cycle.
  - `plan.md`: record each as-built delta.
  - Commit: `docs(CQR-203): record the as-built flags table`.

- [ ] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-203 to In Review and link the PR.
  - Record the PR here.
  - Commit: `docs(CQR-203): hand off the cycle`.
