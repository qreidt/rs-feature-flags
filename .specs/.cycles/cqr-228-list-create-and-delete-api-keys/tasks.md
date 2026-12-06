# Tasks: List, create and delete API keys at /api-keys

CQR-228. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/list-create-and-delete-api-keys`, stacked on
`feat/add-the-api-keys-table-and-api-key-model`. One commit per task, with its checkbox
update in the same commit.

- [x] **1. List, issue and delete API keys**
  - Move CQR-228 to In Progress in Linear when this task starts.
  - Add `api_keys::index`, `create`, `store` and `destroy`, `NewApiKey` and the routes,
    per approach 1.
  - Add `ApiKeys/Index.tsx` and `ApiKeys/Create.tsx` with their headings only, since the
    tests' `component(..)` checks need the files, then the tests of approach 3.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-228): list, issue and delete API keys`.
  - Result, 2026-12-06: CQR-228 moved to In Progress. The handler compiled as sketched,
    with `Environment::find_or_fail` after the `exists` rule. The first risk didn't
    happen: the list gets the flash after a form post. `tests/api_keys.rs` gains 8
    tests, 17 in all. The flash test reads the secret from `page().flash` and checks
    that `find_by_secret` resolves it, then calls `reload()`, which keeps the session,
    to see the flash gone. `each(..)` over the keys needs `etc()` to check only the
    missing fields. `cargo test` passes 219. `clippy` and `fmt --check` are clean.

- [x] **2. Build the key list and create form**
  - Add the types and both pages, per approach 2.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-228): build the API keys list and create form`.
  - Result, 2026-12-06: as planned. The callout is a green-tinted box with the key's
    name as a `Subheading`, the warning as `Text`, and the secret in a `code` that
    breaks anywhere, beside the shared `CopyButton`. The delete column's header is
    screen-reader text, "Actions". `vp fmt` reflowed one description in `Create.tsx`.
    All seven gates pass: `cargo test` 219, `npm test` 156, and `clippy`,
    `fmt --check`, `types:check`, `check` and `build` clean.

- [x] **3. Check it in the browser**
  - Walk through approach 4.
  - Record anything that differs from the plan as an as-built note in `plan.md`.
  - Commit: `docs(CQR-228): record the browser check`.
  - Result, 2026-12-06, in the built-in browser on `http://localhost:8010`, as
    `test@example.com`. Another session's dev server holds port 8000 and Vite's 5173
    in the main checkout, and `preview_start` launches from there, so this worktree's
    `.env` got `SERVER_PORT=8010` and `APP_URL=http://localhost:8010`, and the server
    and Vite (on 5174) ran from a shell. The local database already had the
    `api_keys` table from CQR-227. The sidebar's API keys opens the empty state, with
    the item current there and on the form. The blank form, with browser validation
    off, shows "The name field is required." and "The environment field is
    required.". "Checkout service" on `production` lands on the list with the callout
    and its 43-character secret, and the row reads `sk_UI3Iz…`. With
    `navigator.clipboard` stubbed to record, Copy wrote the secret exactly and read
    "Copied". A reload hides the callout and keeps the row. "Billing worker" on
    `staging` lands above it. Delete on "Checkout service" asks "Delete Checkout
    service?" and names `production`, then removes the row and the callout. Deleting
    "Billing worker" too brings the empty state back, leaving the database as found.
    Light and dark at 1280 px and 375 px read well. At 375 px the secret wraps inside
    its box with Copy below it, and the table scrolls sideways like the other lists.
    No console errors.

- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `features/admin-ui/README.md`, `product.md`, `roadmap.md`,
    `.specs/README.md` and `.cycles/README.md`. The sidebar's API keys item leaves the
    known gaps.
  - Commit: `docs(CQR-228): record the as-built API keys pages`.
  - Result, 2026-12-06: `architecture.md` has a CQR-228 block under Frontend
    structure and counts 219 tests. Its known gaps now say no sidebar item 404s, with
    the starter's light-only `Error` page left for unknown URLs.
    `features/admin-ui/README.md` describes the list, the callout, the form and the
    delete dialog, says every nav item works, and lists CQR-228. `product.md`
    describes the key screens under feature 6. `roadmap.md` marks CQR-228
    implemented, `README.md` adds it and moves the build status to this branch, and
    `.cycles/README.md` gains this cycle.

- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against
    `feat/add-the-api-keys-table-and-api-key-model`, stacked on #29.
  - Move CQR-228 to In Review and link the PR.
  - Commit: `docs(CQR-228): hand off the cycle`.
  - Result, 2026-12-06: PR #30,
    https://github.com/qreidt/rs-feature-flags/pull/30, against
    `feat/add-the-api-keys-table-and-api-key-model`, stacked on #29. CQR-228 is In
    Review with the PR linked. `roadmap.md` and `.cycles/README.md` record the PR.
