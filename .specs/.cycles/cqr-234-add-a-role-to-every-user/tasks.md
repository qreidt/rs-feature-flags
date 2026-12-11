# Tasks: Add a role to every user

CQR-234. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/add-a-role-to-every-user`, cut from `main`. One commit per task, with its
checkbox update in the same commit.

- [x] **1. Add the role column, `Role`, and the shared role**
  - Move CQR-234 to In Progress in Linear when this task starts.
  - Write the tests of approach 5 and see them fail to compile.
  - Generate the migration and fill it per approach 1. Add `Role`, the helpers and the
    factory states per approach 2, the prop and type per approach 3, and the seeder
    users per approach 4.
  - Run `laravel migrate` on the local database and check `test@example.com` is an admin.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-234): add a role to every user`.
  - Result, 2026-12-07: CQR-234 moved to In Progress. The 7 tests of approach 5 in
    `tests/users.rs` failed to compile first: no `Role`, no `role` field, no `editor()`
    or `viewer()`. The migration is `2026_12_08_015421_add_role_to_users_table.rs`, its
    timestamp in UTC. Neither risk happened: `#[default]` works on the enum field with
    no `Default` derive, and a row holding `owner` makes `User::find` return an error.
    `laravel migrate` ran it on the local database, where `test@example.com` came out
    `admin`. The local database then got `editor@example.com` and `viewer@example.com`
    by hand, with the test user's password hash, since the seeder can't run twice.
    `cargo test` passes 236, 7 of them new. `clippy` and `fmt --check` are clean, and
    the four npm gates pass.

- [x] **2. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`. Record features 4 to 6 as merged, PRs #18 to #31.
  - Commit: `docs(CQR-234): record the as-built user roles`.
  - Result, 2026-12-07: `architecture.md` adds a CQR-234 block under Auth and counts
    236 tests. `product.md` marks features 1 to 6 merged and feature 7 in progress, and
    adds Role to the glossary. `roadmap.md` marks v1 · Core done, every feature 4 to 6
    ticket merged, and adds a Feature 7 table. `README.md` moves features 4 to 6 to
    done, adds feature 7 in progress and the Projects and Roles spec, and moves the
    build status to this branch. `.cycles/README.md` gains this cycle and marks PRs #18
    to #31 merged. `features/admin-ui/README.md` is unchanged: no page changed.

- [x] **3. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-234 to In Review and link the PR.
  - Commit: `docs(CQR-234): hand off the cycle`.
  - Result, 2026-12-07: PR #32, https://github.com/qreidt/rs-feature-flags/pull/32,
    against `main`. CQR-234 is In Review with the PR linked. `roadmap.md` and
    `.cycles/README.md` record the PR.
