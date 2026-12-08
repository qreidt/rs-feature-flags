# Tasks: Add a role to every user

CQR-234. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/add-a-role-to-every-user`, cut from `main`. One commit per task, with its
checkbox update in the same commit.

- [ ] **1. Add the role column, `Role`, and the shared role**
  - Move CQR-234 to In Progress in Linear when this task starts.
  - Write the tests of approach 5 and see them fail to compile.
  - Generate the migration and fill it per approach 1. Add `Role`, the helpers and the
    factory states per approach 2, the prop and type per approach 3, and the seeder
    users per approach 4.
  - Run `laravel migrate` on the local database and check `test@example.com` is an admin.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-234): add a role to every user`.

- [ ] **2. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`. Record features 4 to 6 as merged, PRs #18 to #31.
  - Commit: `docs(CQR-234): record the as-built user roles`.

- [ ] **3. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-234 to In Review and link the PR.
  - Commit: `docs(CQR-234): hand off the cycle`.
