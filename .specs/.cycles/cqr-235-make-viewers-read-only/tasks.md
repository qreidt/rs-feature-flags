# Tasks: Make viewers read-only

CQR-235. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/make-viewers-read-only`, cut from `feat/add-a-role-to-every-user`. One
commit per task, with its checkbox update in the same commit.

- [ ] **1. Enforce the roles on the server**
  - Move CQR-235 to In Progress in Linear when this task starts.
  - Write the tests of approach 5 and see them fail.
  - Add the policies per approach 1, the checks per approach 2 and `auth.can` per
    approach 3.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-235): enforce roles on every write`.

- [ ] **2. Hide what each role can't use**
  - Add `Can` to the types and change the pages per approach 4.
  - Check in the built-in browser as the seeded admin, editor and viewer, at 375 px and
    1280 px, light and dark.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-235): hide controls a role can't use`.

- [ ] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-235): record the as-built roles`.

- [ ] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/add-a-role-to-every-user`, stacked on
    #32.
  - Move CQR-235 to In Review and link the PR.
  - Commit: `docs(CQR-235): hand off the cycle`.
