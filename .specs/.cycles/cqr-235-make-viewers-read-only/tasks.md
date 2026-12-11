# Tasks: Make viewers read-only

CQR-235. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/make-viewers-read-only`, cut from `feat/add-a-role-to-every-user`. One
commit per task, with its checkbox update in the same commit.

- [x] **1. Enforce the roles on the server**
  - Move CQR-235 to In Progress in Linear when this task starts.
  - Write the tests of approach 5 and see them fail.
  - Add the policies per approach 1, the checks per approach 2 and `auth.can` per
    approach 3.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-235): enforce roles on every write`.
  - Result, 2026-12-07: CQR-235 moved to In Progress. `tests/roles.rs` has 9 tests, two
    more than approach 5: a viewer still reads every page, and an editor changes a
    rollout on its own. The four denial tests failed first, the other five passed,
    since today everyone may do everything. The policies, checks and `auth.can` went
    in as planned, with one as-built delta: `ApiKeyPolicy` has `create` and `delete`
    but no `update`, since nothing edits a key. The viewer's write list is 17 routes
    and the form-page list 9, not 7: the rule forms count too. Neither risk happened:
    `route("sdk_connection")` binds the connection, and `request.can` works inside the
    middleware's `json!`. `cargo test` passes 245, 9 of them new. `clippy` and
    `fmt --check` are clean.

- [x] **2. Hide what each role can't use**
  - Add `Can` to the types and change the pages per approach 4.
  - Check in the built-in browser as the seeded admin, editor and viewer, at 375 px and
    1280 px, light and dark.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-235): hide controls a role can't use`.
  - Result, 2026-12-07: `Can` is in `types/index.ts` and the six pages follow approach 4.
    On the flag page a new `EnvironmentState` shows the key and an On or Off badge
    where the switch was; the rule sentence stays and its rollout field goes. In the
    browser the viewer saw no Create, Edit, Delete, switch, Add rule or move buttons and
    no edit links on environments, at 375 px and 1280 px, light and dark. The editor saw
    the flag and connection controls and none for environments or keys. The admin saw
    everything. `types:check`, `check`, `npm test` and `build` pass. The Rust code didn't
    change since task 1, so its three gates stand.

- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-235): record the as-built roles`.
  - Result, 2026-12-07: `architecture.md` has a CQR-235 block under Auth, `auth.can` in
    the request flow and 245 tests in the gates. `product.md` says what each role may
    change, and `roadmap.md` marks CQR-235 implemented. `.specs/README.md` has the
    status and build status on this branch, `.cycles/README.md` the cycle entry, and
    `features/admin-ui/README.md` a design decision on hiding controls by role.

- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/add-a-role-to-every-user`, stacked on
    #32.
  - Move CQR-235 to In Review and link the PR.
  - Commit: `docs(CQR-235): hand off the cycle`.
  - Result, 2026-12-07: PR #33, https://github.com/qreidt/rs-feature-flags/pull/33,
    against `feat/add-a-role-to-every-user`, stacked on #32. CQR-235 is In Review with
    the PR linked. `roadmap.md` and `.cycles/README.md` record the PR.
