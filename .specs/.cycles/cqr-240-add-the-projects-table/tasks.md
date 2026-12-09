# Tasks: Add the projects table and Project model

CQR-240. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/add-the-projects-table`, cut from `feat/accept-an-invitation`. One commit
per task, with its checkbox update in the same commit.

- [ ] **1. Store projects and a flag's project**
  - Move CQR-240 to In Progress in Linear when this task starts.
  - Write the model tests of approach 4, all but the seeder ones, and see them fail.
  - Add both migrations, `Project`, `ProjectFactory` and `Flag::project`, per approaches
    1 and 2. Run the migrations locally.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-240): add projects and a flag's project`.

- [ ] **2. Seed the checkout project**
  - Write the two seeder tests and see them fail.
  - Add the `projects` seeder and give `checkout-redesign` its project, per approach 3.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-240): seed the checkout project`.

- [ ] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`.
  - Commit: `docs(CQR-240): record the as-built projects table`.

- [ ] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/accept-an-invitation`, stacked on #37.
  - Move CQR-240 to In Review and link the PR.
  - Commit: `docs(CQR-240): hand off the cycle`.
