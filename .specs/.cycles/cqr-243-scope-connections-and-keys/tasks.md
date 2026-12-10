# Tasks: Limit an SDK connection or API key to one project

CQR-243. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/scope-connections-and-keys`, cut from `feat/flags-in-projects`. One
commit per task, with its checkbox update in the same commit.

- [x] **1. Scope an SDK connection to a project**
  - Move CQR-243 to In Progress in Linear when this task starts.
  - Write the `tests/sdk_payloads.rs` and `tests/sdk_connections.rs` tests from the
    plan, and see them fail.
  - Add the `sdk_connections` migration, `SdkConnection::project`, the scoped
    `for_environment`, the new cache key, the create form's select, and the badge on
    the list, page and edit form, per approaches 1 to 3.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-243): scope an SDK connection to a project`.
  - Result, 2026-12-09: CQR-243 moved to In Progress. Seven new tests didn't compile
    first, with no `project_id` on `SdkConnection`, then passed. `tests/sdk_payloads.rs`:
    a scoped connection serves only its project's flags while an unscoped one in the
    same environment serves all three, asked scoped first, with both cache keys
    present; and moving a flag out of the project and back through the flag form drops
    it from the next payload and adds it again. The plan's separate "cache apart" test
    became those cache assertions. `a_second_request_comes_from_the_cache` now checks
    the `:all:` key. `tests/sdk_connections.rs`: the form's projects by name, saving
    with a project and with an empty value as every flag, an unknown project refused,
    an update ignoring a sent `project_id` for a scoped and an unscoped connection,
    and the project on the list, page and edit form. The plan's risk didn't happen:
    the test cache keeps payloads between requests. Built as planned, with
    `for_environment` taking `project_id: Option<u64>` rather than a `Project`, since
    the connection and key already hold the id; evaluations pass `None` until task 2.
    `ProjectSelect` takes `none` and `hint`, and `components/project-badge.tsx` is a
    sky badge with a folder icon. `cargo test` passes 322, 7 new; `clippy`,
    `fmt --check`, `types:check` and `check` are clean.

- [x] **2. Scope an API key to a project**
  - Write the `tests/api_evaluations.rs` and `tests/api_keys.rs` tests from the plan,
    and see them fail.
  - Add the `api_keys` migration, `ApiKey::project`, `issue`'s project, the scoped
    evaluation, the create form's select and the list's badge, per approaches 1 to 3.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-243): scope an API key to a project`.
  - Result, 2026-12-09: five new tests didn't compile first, with `issue` taking no
    project, then passed. `tests/api_evaluations.rs`: a key in `checkout` gets only
    `checkout-redesign` back, and an unscoped key in the same environment all three.
    `tests/api_keys.rs`: `issue` keeps the project or none, the form lists projects by
    name, the form saves a key with a project and with an empty value as every flag,
    with the project on the list, and an unknown project is refused. Every existing
    `ApiKey::issue` call, in the handler and in `tests/api_evaluations.rs`,
    `tests/api_keys.rs` and `tests/roles.rs`, now passes `None`. The migration's file
    name was written by hand with the CLI's timestamp format, since `laravel
    make:migration` compiles the app and the app didn't compile mid-change. Keys have
    no edit form, so "fixed once created" needs no update test. `cargo test` passes
    327, 5 new; `clippy`, `fmt --check`, `types:check` and `check` are clean.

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
