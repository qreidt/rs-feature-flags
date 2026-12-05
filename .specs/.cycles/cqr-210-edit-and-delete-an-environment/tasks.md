# Tasks: Edit and delete an environment

CQR-210. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/edit-and-delete-an-environment`, stacked on
`feat/list-and-create-environments`. One commit per task, with its checkbox update in
the same commit.

- [ ] **1. Update and delete environments**
  - Move CQR-210 to In Progress in Linear when this task starts.
  - Add `EditEnvironment`, `environments::edit`, `update` and `destroy`, and the
    routes, per approaches 1 and 2.
  - Add `Environments/Edit.tsx` with its heading only, then the tests of approach 4.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-210): update and delete environments`.

- [ ] **2. Build the edit form and the delete dialog**
  - Finish `Environments/Edit.tsx` and link the list rows, per approach 3.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-210): build the environment edit form`.

- [ ] **3. Check it in a browser**
  - Walk through approach 5.
  - Record anything that differs from the plan as an as-built note in `plan.md`.
  - Commit: `docs(CQR-210): record the browser check`.

- [ ] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `features/admin-ui/README.md`, `roadmap.md`, `.specs/README.md`
    and `.cycles/README.md`.
  - Commit: `docs(CQR-210): record the as-built environment edit form`.

- [ ] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/list-and-create-environments`.
  - Move CQR-210 to In Review and link the PR.
  - Commit: `docs(CQR-210): hand off the cycle`.
