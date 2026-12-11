# Tasks: Add the attributes table and Attribute model

CQR-255. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/add-the-attributes-table`, cut from `main`. One commit per task, with its
checkbox update in the same commit.

- [ ] **1. Store attributes**
  - Move CQR-255 to In Progress in Linear when this task starts.
  - Write the model tests of approach 4, all but the seeder one, and see them fail.
  - Add the migration, `Attribute`, `DataType`, the factory and the policy, per
    approaches 1 and 2. Run the migration locally.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-255): store attributes`.

- [ ] **2. Seed the example attributes**
  - Write the seeder test and see it fail.
  - Add the `attributes` seeder, per approach 3, and run it locally.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-255): seed the example attributes`.

- [ ] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`.
  - Record feature 9 as merged, PRs #49 to #53, in the roadmap and the README's status.
  - Commit: `docs(CQR-255): record the as-built attributes table`.

- [ ] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-255 to In Review and link the PR.
  - Commit: `docs(CQR-255): hand off the cycle`.
