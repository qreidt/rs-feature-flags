# Tasks: List and create SDK connections at /sdk-connections

CQR-225. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/list-and-create-sdk-connections`, stacked on
`feat/add-the-sdk-connections-table-and-sdk-connection-model`. One commit per task, with
its checkbox update in the same commit.

- [x] **1. List and store SDK connections**
  - Move CQR-225 to In Progress in Linear when this task starts.
  - Add `sdk_connections::index`, `create` and `store`, `NewSdkConnection`, the routes
    and the seeder, per approaches 1 and 2.
  - Add `SdkConnections/Index.tsx` and `SdkConnections/Create.tsx` with their headings
    only, since the tests' `component(..)` checks need the files, then the tests of
    approach 4.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-225): list and store SDK connections`.
  - Result, 2026-12-06: CQR-225 moved to In Progress. The handler, routes and seeder
    compiled as sketched, and `create!(SdkConnection { ..input })` needs no key. The
    first risk didn't happen: a blank select reads "The environment field is
    required." on the `u64` field. `tests/sdk_connections.rs` gains 9 tests, 16 in all.
    The 04 session's dev server, still running under nodemon, holds
    `target/debug/rs-feature-flags.exe`, so the gates run with
    `CARGO_TARGET_DIR=target/cqr-tests`. `cargo test` passes 174. `clippy` and
    `fmt --check` are clean.

- [x] **2. Build the list, the create form and the copy button**
  - Add the `SdkConnection` type, `copy-button.tsx` and both pages, per approach 3.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-225): build the SDK connections list and create form`.
  - Result, 2026-12-06: as planned. The copy button uses the 16 px solid
    `ClipboardDocumentIcon` and `CheckIcon`, and ignores a failed write. `vp check`
    reflowed one description in `Create.tsx`. All seven gates pass: `cargo test` 174,
    `npm test` 57 plus the worktree copy's 24, and `clippy`, `fmt --check`,
    `types:check`, `check` and `build` clean.

- [x] **3. Check it in the browser**
  - Walk through approach 5.
  - Record anything that differs from the plan as an as-built note in `plan.md`.
  - Commit: `docs(CQR-225): record the browser check`.
  - Result, 2026-12-06, in the built-in browser on `http://localhost:8000`, the 04
    session's dev server, which nodemon rebuilt with this branch, as
    `test@example.com`. `laravel db:seed sdk_connections` added the example to the
    existing database rather than `migrate:fresh`. The sidebar's SDK connections
    opens the list with "Example web app" on a `development` badge, and the item is
    current there and on the form. The pane denies the clipboard, so Copy read
    "Couldn't copy" after the fix in as-built note 1, and back to "Copy" after two
    seconds. With `navigator.clipboard` stubbed to record, Copy wrote
    `sdk-A7qujAUg9uNhhXso`, the listed key, and read "Copied". The blank form, with
    browser validation off, shows "The name field is required." and "The environment
    field is required.". "iOS app" on `production` lands as the last row with its own
    key. Dark and light read well, and at 375 px the table scrolls sideways like the
    environments list. No console errors besides the rejection the fix removed. The
    empty state wasn't seen, since the database has connections. A test covers its
    prop.

- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `features/admin-ui/README.md`, `product.md`, `roadmap.md`,
    `.specs/README.md` and `.cycles/README.md`. The sidebar's SDK connections item
    leaves the known gaps.
  - Commit: `docs(CQR-225): record the as-built SDK connections pages`.
  - Result, 2026-12-06: `architecture.md` has a CQR-225 block under Frontend
    structure and counts 174 tests. Its known gaps keep only API keys as a 404 and gain
    the clipboard's HTTPS or `localhost` limit. `features/admin-ui/README.md` describes
    the list, the form and the copy button, and API keys is its last 404.
    `product.md` describes the list and form under feature 5. `roadmap.md` marks
    CQR-225 implemented, `README.md` adds it and moves the build status to this
    branch, and `.cycles/README.md` gains this cycle.

- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against
    `feat/add-the-sdk-connections-table-and-sdk-connection-model`, stacked on #22.
  - Move CQR-225 to In Review and link the PR.
  - Commit: `docs(CQR-225): hand off the cycle`.
  - Result, 2026-12-06: PR #23,
    https://github.com/qreidt/rs-feature-flags/pull/23, against
    `feat/add-the-sdk-connections-table-and-sdk-connection-model`, stacked on #22.
    CQR-225 is In Review with the PR linked. `roadmap.md` and `.cycles/README.md`
    record the PR.
