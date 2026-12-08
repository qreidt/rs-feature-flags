# Tasks: Protect production from editors

CQR-236. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/protect-production-from-editors`, cut from `feat/make-viewers-read-only`.
One commit per task, with its checkbox update in the same commit.

- [ ] **1. Let admins protect an environment**
  - Move CQR-236 to In Progress in Linear when this task starts.
  - Write the `tests/environments.rs` tests of approach 6 and see them fail.
  - Add the migration, the model field and factory state, the inputs, the form switch,
    the list badge, the seeder change and `protected` on the `Environment` type, per
    approaches 1, 2 and 5. Run the migration locally.
  - Check the forms in the built-in browser as the seeded admin.
  - Done when: the Rust gates pass, and `types:check` and `check`.
  - Commit: `feat(CQR-236): let admins protect an environment`.

- [ ] **2. Keep editors out of protected environments**
  - Write the `tests/roles.rs` tests of approach 6 and see them fail.
  - Add `FlagPolicy::update_environment`, swap it into the six checks, and add
    `changeable_environments` and the lock line, per approaches 3 and 4.
  - Check in the built-in browser as the seeded admin, editor and viewer, at 375 px and
    1280 px, light and dark.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-236): keep editors out of protected environments`.

- [ ] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-236): record the as-built protection`.

- [ ] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/make-viewers-read-only`, stacked on #33.
  - Move CQR-236 to In Review and link the PR.
  - Commit: `docs(CQR-236): hand off the cycle`.
