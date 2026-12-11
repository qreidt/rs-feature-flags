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

- [x] **3. Keep a used project from being deleted**
  - Write the `tests/projects.rs` tests from the plan, and see them fail.
  - Widen `projects::destroy` and `edit`, and the dialog, per approach 4.
  - Run the migrations locally. Check in the built-in browser as the seeded admin, at
    375 px and 1280 px, light and dark: create a connection and a key in `checkout`,
    see their badges, fetch the connection's payload, try to delete `checkout`, then
    delete the throwaway connection and key.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-243): keep a used project from being deleted`.
  - Result, 2026-12-09: two new tests failed first. Deleting a project used only by a
    connection returned a 500 from `sdk_connections_project_id_foreign`, and the edit
    page had no `sdk_connections_count`. `destroy` now counts flags, SDK connections
    and API keys and names only the ones in use, joined as a sentence: "Move or delete
    its 3 flags, 1 SDK connection and 1 API key first." `edit` loads all three counts
    with one `load_count` tuple, and the dialog lists each use with a link to
    `/flags?project=key`, `/sdk-connections` or `/api-keys`. Both migrations ran
    locally. In the browser as the seeded admin, a throwaway "Checkout web" connection
    and "Checkout service" key in `development` and `checkout` showed the Checkout
    badge on the create forms, both lists, the connection page and its read-only edit
    field. The connection's payload held only `checkout-redesign` while the seeded
    unscoped connection in `development` held both flags, and the key evaluated only
    `checkout-redesign`. The `checkout` dialog listed 1 flag, 1 SDK connection and
    1 API key. Both throwaways were deleted, after which it listed only the flag.
    Checked at 1280 px light, and at 375 px dark and light. At 375 px `/api-keys` was
    still 524 px wide, the known gap from CQR-238: its `sr-only` Actions header now
    gets `relative`, as on `/users`, and the page fits at 375 px. `cargo test` passes
    329, 2 new; `clippy`, `fmt --check`, `types:check`, `check`, `npm test` (555)
    and `npm run build` are clean.

- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-243): record the as-built project scopes`.
  - Result, 2026-12-09: all six updated. `architecture.md` gets the CQR-243 data
    section, `issue`'s new argument, the payload cache key with the project, 329 tests
    in the gates table, and loses the `/api-keys` width gap, closed in task 3.
    `product.md`, `roadmap.md` and `.specs/README.md` call feature 7 built and in
    review, with CQR-243 as PR #41. `.cycles/README.md` adds this cycle, and
    `features/admin-ui/README.md` the forms, badges, page row and delete dialog.

- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/flags-in-projects`, stacked on #40.
  - Move CQR-243 to In Review and link the PR.
  - Commit: `docs(CQR-243): hand off the cycle`.
  - Result, 2026-12-09: pushed `feat/scope-connections-and-keys` and opened
    [PR #41](https://github.com/qreidt/rs-feature-flags/pull/41) against
    `feat/flags-in-projects`, stacked on #40. CQR-243 is In Review with the PR linked.
    This ends feature 7: CQR-234 to CQR-243 are PRs #32 to #41, each against the one
    before it, the first against `main`. None is merged.
