# Tasks: Limit an SDK connection or API key to one project

CQR-243. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/scope-connections-and-keys`, cut from `feat/flags-in-projects`. One
commit per task, with its checkbox update in the same commit.

- [ ] **1. Scope an SDK connection to a project**
  - Move CQR-243 to In Progress in Linear when this task starts.
  - Write the `tests/sdk_payloads.rs` and `tests/sdk_connections.rs` tests from the
    plan, and see them fail.
  - Add the `sdk_connections` migration, `SdkConnection::project`, the scoped
    `for_environment`, the new cache key, the create form's select, and the badge on
    the list, page and edit form, per approaches 1 to 3.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-243): scope an SDK connection to a project`.

- [ ] **2. Scope an API key to a project**
  - Write the `tests/api_evaluations.rs` and `tests/api_keys.rs` tests from the plan,
    and see them fail.
  - Add the `api_keys` migration, `ApiKey::project`, `issue`'s project, the scoped
    evaluation, the create form's select and the list's badge, per approaches 1 to 3.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-243): scope an API key to a project`.

- [ ] **3. Keep a used project from being deleted**
  - Write the `tests/projects.rs` tests from the plan, and see them fail.
  - Widen `projects::destroy` and `edit`, and the dialog, per approach 4.
  - Run the migrations locally. Check in the built-in browser as the seeded admin, at
    375 px and 1280 px, light and dark: create a connection and a key in `checkout`,
    see their badges, fetch the connection's payload, try to delete `checkout`, then
    delete the throwaway connection and key.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-243): keep a used project from being deleted`.

- [ ] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-243): record the as-built project scopes`.

- [ ] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/flags-in-projects`, stacked on #40.
  - Move CQR-243 to In Review and link the PR.
  - Commit: `docs(CQR-243): hand off the cycle`.
