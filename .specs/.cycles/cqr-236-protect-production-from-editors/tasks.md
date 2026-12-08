# Tasks: Protect production from editors

CQR-236. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/protect-production-from-editors`, cut from `feat/make-viewers-read-only`.
One commit per task, with its checkbox update in the same commit.

- [x] **1. Let admins protect an environment**
  - Move CQR-236 to In Progress in Linear when this task starts.
  - Write the `tests/environments.rs` tests of approach 6 and see them fail.
  - Add the migration, the model field and factory state, the inputs, the form switch,
    the list badge, the seeder change and `protected` on the `Environment` type, per
    approaches 1, 2 and 5. Run the migration locally.
  - Check the forms in the built-in browser as the seeded admin.
  - Done when: the Rust gates pass, and `types:check` and `check`.
  - Commit: `feat(CQR-236): let admins protect an environment`.
  - Result, 2026-12-07: CQR-236 moved to In Progress. The six `tests/environments.rs`
    tests failed first, to compile, then passed, sending `protected=on` form-encoded as
    the browser does. Built as planned. The local migration ran, leaving all three
    environments unprotected. In the browser, as the seeded admin, the edit form saved
    `production` protected, the list showed its lock badge at 1280 px light and 375 px
    dark, and the edit form reopened with the switch on. That settles the first risk:
    the switch decodes as a checkbox does. `cargo test` passes 251, 6 of them new.
    `clippy`, `fmt --check`, `types:check` and `check` are clean.

- [x] **2. Keep editors out of protected environments**
  - Write the `tests/roles.rs` tests of approach 6 and see them fail.
  - Add `FlagPolicy::update_environment`, swap it into the six checks, and add
    `changeable_environments` and the lock line, per approaches 3 and 4.
  - Check in the built-in browser as the seeded admin, editor and viewer, at 375 px and
    1280 px, light and dark.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-236): keep editors out of protected environments`.
  - Result, 2026-12-07: the four `tests/roles.rs` tests went in first. The two
    "changes" tests failed with a 404 at first for a reason of their own: the rule
    update saves the rule without a rollout, so the rollout write now comes before it.
    Then only the 403 and prop tests failed, as intended. Built as planned, settling
    the second risk: `route("flag"), route("environment")` works in
    `#[validate(authorize(..))]`. In the browser, with `production` protected: the
    editor saw switches and Add rule on development and staging, and on production the
    Off badge and "Only admins can change production." with the lock, at 1280 px light
    and 375 px dark. The viewer saw no lock line and no switch; the admin saw all three
    switches and Add rule buttons. `cargo test` passes 255, 4 of them new. All seven
    gates pass.

- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-236): record the as-built protection`.
  - Result, 2026-12-07: `architecture.md` has a CQR-236 block under Auth, the column
    under Data, 255 tests in the gates and the default-value gap under known technical
    gaps. `product.md` adds protection to feature 7 and the glossary, and `roadmap.md`
    marks CQR-236 implemented. `.specs/README.md` has the status and build status on
    this branch, `.cycles/README.md` the cycle entry, and `features/admin-ui/README.md`
    a design decision on the lock.

- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/make-viewers-read-only`, stacked on #33.
  - Move CQR-236 to In Review and link the PR.
  - Commit: `docs(CQR-236): hand off the cycle`.
  - Result, 2026-12-07: PR #34, https://github.com/qreidt/rs-feature-flags/pull/34,
    against `feat/make-viewers-read-only`, stacked on #33. CQR-236 is In Review with the
    PR linked. `roadmap.md` and `.cycles/README.md` record the PR.
