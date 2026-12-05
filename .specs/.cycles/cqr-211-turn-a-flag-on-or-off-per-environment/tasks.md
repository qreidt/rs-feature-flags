# Tasks: Turn a flag on or off per environment

CQR-211. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/turn-a-flag-on-or-off-per-environment`, stacked on
`feat/edit-and-delete-an-environment`. One commit per task, with its checkbox update in
the same commit.

- [ ] **1. Add the flag_environments table and the FlagEnvironment model**
  - Move CQR-211 to In Progress in Linear when this task starts.
  - Generate the migration and fill it per approach 1. Add the model, its factory and
    `Flag::flag_environments` per approach 2, and the seeder change per approach 5.
  - Add `tests/flag_environments.rs` with the factory, unique pair, both cascades and
    seeder rows of approach 6.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-211): add the flag_environments table and FlagEnvironment model`.

- [ ] **2. Toggle a flag per environment**
  - Add `flags::environments::update`, `ToggleEnvironment` and the route per approach 3,
    and the new `flags::show` per approach 4.
  - Add the remaining tests of approach 6.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-211): toggle a flag per environment`.

- [ ] **3. Show a switch per environment on the flag page**
  - Add the types and the Environments section of `Flags/Show.tsx`, per approach 4.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-211): show a switch per environment on the flag page`.

- [ ] **4. Check it in a browser**
  - Walk through approach 7.
  - Record anything that differs from the plan as an as-built note in `plan.md`.
  - Commit: `docs(CQR-211): record the browser check`.

- [ ] **5. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `features/admin-ui/README.md`, `product.md`, `roadmap.md`,
    `.specs/README.md` and `.cycles/README.md`.
  - Commit: `docs(CQR-211): record the as-built environment switches`.

- [ ] **6. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/edit-and-delete-an-environment`.
  - Move CQR-211 to In Review and link the PR.
  - Commit: `docs(CQR-211): hand off the cycle`.
