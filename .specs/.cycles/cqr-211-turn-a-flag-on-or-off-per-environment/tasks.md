# Tasks: Turn a flag on or off per environment

CQR-211. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/turn-a-flag-on-or-off-per-environment`, stacked on
`feat/edit-and-delete-an-environment`. One commit per task, with its checkbox update in
the same commit.

- [x] **1. Add the flag_environments table and the FlagEnvironment model**
  - Move CQR-211 to In Progress in Linear when this task starts.
  - Generate the migration and fill it per approach 1. Add the model, its factory and
    `Flag::flag_environments` per approach 2, and the seeder change per approach 5.
  - Add `tests/flag_environments.rs` with the factory, unique pair, both cascades and
    seeder rows of approach 6.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-211): add the flag_environments table and FlagEnvironment model`.
  - Result, 2026-12-05: CQR-211 moved to In Progress. The migration is
    `2026_12_05_154952_create_flag_environments_table.rs`. The model, the factory with
    parent factories, `Flag::flag_environments` and the seeder compiled as sketched.
    The factory's `for_` attaches rows to one flag or environment in the cascade
    tests. `tests/flag_environments.rs` has 6 tests: the 5 planned rows plus one that
    `db:seed flags` alone writes no row. `cargo test` passes 78. `clippy` and
    `fmt --check` are clean. `laravel migrate` on the local database made
    `flag_environments_flag_id_foreign`, `flag_environments_environment_id_foreign` and
    `flag_environments_flag_id_environment_id_unique`.

- [x] **2. Toggle a flag per environment**
  - Add `flags::environments::update`, `ToggleEnvironment` and the route per approach 3,
    and the new `flags::show` per approach 4.
  - Add the remaining tests of approach 6.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-211): toggle a flag per environment`.
  - Result, 2026-12-05: the handler, the upsert with `row!` taking `&flag` and
    `&environment`, and `flag.load(..)` compiled as sketched, so neither risk happened:
    `{environment}` binds without scoping. One test change: a guest's JSON request
    gets a `401`, not a redirect, so the guest test sends the body the way Inertia's
    router does, with `x-inertia` and an HTML `accept`, and gets the redirect to
    `/login` (as-built note 1). `tests/flag_environments.rs` has 13 tests. `cargo test`
    passes 85. `clippy` and `fmt --check` are clean.

- [x] **3. Show a switch per environment on the flag page**
  - Add the types and the Environments section of `Flags/Show.tsx`, per approach 4.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-211): show a switch per environment on the flag page`.
  - Result, 2026-12-05: as planned, in a `SwitchGroup` of `SwitchField`s. The switches
    use the kit's `green` color, which CQR-212's on badges will match. All seven gates
    pass: `cargo test` 85, `npm test` 24, and `clippy`, `fmt --check`, `types:check`,
    `check` and `build` clean.

- [x] **4. Check it in a browser**
  - Walk through approach 7.
  - Record anything that differs from the plan as an as-built note in `plan.md`.
  - Commit: `docs(CQR-211): record the browser check`.
  - Result, 2026-12-05, in the built-in browser on `http://localhost:8000`, as
    `test@example.com`, after `laravel migrate:fresh --seed`: `checkout-redesign` shows
    three switches with `development` on. Turning `staging` on and `development` off
    kept the scroll position, and after a reload the switches read the same. The
    database then held two rows for the flag, `development` off and `staging` on.
    `welcome-message` shows all three off. Emptying `environments` by hand removed both
    rows through the cascade, and the page showed the line with its "Create one" link
    to `/environments`. A reseed restored the data. Light and dark both read well. The
    only console errors came from the dev server restarting after Rust changes. No
    other as-built delta.

- [x] **5. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `features/admin-ui/README.md`, `product.md`, `roadmap.md`,
    `.specs/README.md` and `.cycles/README.md`.
  - Commit: `docs(CQR-211): record the as-built environment switches`.
  - Result, 2026-12-05: all six updated. `product.md` now describes feature 2 as built
    so far.

- [x] **6. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/edit-and-delete-an-environment`.
  - Move CQR-211 to In Review and link the PR.
  - Commit: `docs(CQR-211): hand off the cycle`.
  - Result, 2026-12-05: pushed and opened
    [PR #9](https://github.com/qreidt/rs-feature-flags/pull/9) against
    `feat/edit-and-delete-an-environment`. CQR-211 is In Review in Linear with the PR
    linked.
