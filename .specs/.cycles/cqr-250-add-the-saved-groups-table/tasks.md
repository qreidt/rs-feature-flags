# Tasks: Add the saved_groups table and SavedGroup model

CQR-250. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/add-the-saved-groups-table`, cut from `main`. One commit per task, with
its checkbox update in the same commit.

- [ ] **1. Store saved groups**
  - Move CQR-250 to In Progress in Linear when this task starts.
  - Write the model tests of approach 4, all but the seeder one, and see them fail.
  - Add the migration, `SavedGroup`, `GroupKind`, the factory and the policy, per
    approaches 1 and 2. Run the migration locally.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-250): store saved groups`.

- [ ] **2. Seed the example groups**
  - Write the seeder test and see it fail.
  - Add the `saved_groups` seeder, per approach 3, and run it locally.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-250): seed the example groups`.

- [ ] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`.
  - Record features 7 and 8 as merged, PR #42 and PRs #43 to #48, in the roadmap and
    the README's status.
  - Commit: `docs(CQR-250): record the as-built saved groups table`.

- [ ] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-250 to In Review and link the PR.
  - Commit: `docs(CQR-250): hand off the cycle`.
