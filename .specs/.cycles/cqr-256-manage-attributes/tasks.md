# Tasks: List, create, edit and archive attributes at /attributes

CQR-256. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/manage-attributes`, cut from `feat/add-the-attributes-table`. One commit
per task, with its checkbox update in the same commit.

- [x] **1. Count each attribute's uses**
  - Move CQR-256 to In Progress in Linear when this task starts.
  - Write the uses test of approach 5 against `AttributeUse::all()` and see it fail.
  - Add `AttributeUse`, per approach 1.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-256): count each attribute's uses`.
  - Result, 2026-12-11: CQR-256 moved to In Progress. The uses test failed first, to
    compile, then passed: a live rule and its draft copy count once, a draft copy on a
    new attribute counts for it, a rollout names its hash attribute and a rule without
    one doesn't, `in_group` reads its attribute and `matches_group` names none, a
    discarded draft counts for nothing, and ID and condition groups name their
    attributes. Built as planned, with the row tuple named `RuleNames` for clippy.
    `cargo test` passes 429; `clippy` and `fmt --check` are clean.

- [x] **2. Serve `/attributes`**
  - Write the handler tests of approach 5, the roles and audit log ones too, and see
    them fail.
  - Add the handler, routes, audit subject and link, and `manage_attributes`, per
    approaches 2 and 3.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-256): serve /attributes`.
  - Result, 2026-12-11: the eleven handler tests, the `manage_attributes` row in
    `tests/roles.rs` and the attribute link test in `tests/audit_log.rs` failed first, to
    compile, then passed. Built as planned. Neither risk happened: `account.plan` binds
    in every route, and `AttributeRow` flattens the model and its `AttributeUse`. As-built
    deltas: the three pages exist as bare headings, since the Inertia component check
    needs a page file, and task 3 fills them in; the handler's `describe` reads the
    refusal's counts, "1 rule and 1 saved group", with a unit test. `cargo test` passes
    442, 13 new; `clippy` and `fmt --check` are clean.

- [x] **3. Build the pages**
  - Write the `describeUse` and audit sentence Vitest rows and see them fail.
  - Add the types, `describeUse`, `DataTypeBadge`, `AttributeForm`, the three pages,
    the sidebar entry and the audit filter, per approaches 3 and 4.
  - Check in the built-in browser at 375 px and 1280 px, light and dark: the list, the
    empty state, create, edit, archive, unarchive and delete, as an editor and a viewer.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-256): manage attributes from the admin`.
  - Result, 2026-12-11: the seven `describeUse` rows and the five attribute sentences
    failed first, then passed. Built as planned. Browser check as the seeded editor and
    viewer: the list with real counts ("1 rule, 1 group" on `id`), creating
    `account.tier` as an enum with a blank line and a repeat (saved as three values),
    its edit page on the dotted key, Archive to the archived section, Unarchive from
    the list, a description save, the four audit sentences linking to the edit page,
    and Delete through its dialog. An in-use attribute shows no Delete. The viewer
    sees no Add attribute and a read-only edit page with no buttons. Checked at 1280 px
    light and 375 px dark, with no page overflow and no console errors. Not checked in
    the browser: the empty state, since the local database has the seeded five, and
    the refusal banner, which only a race reaches; `bad_input_is_rejected` and
    `an_attribute_in_use_cant_be_deleted` cover the server side. Gates: `cargo test`
    442, `clippy`, `fmt`, `types:check`, `check` clean, `npm test` 668 (272 in the
    repo, 12 new), build ok.

- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `features/admin-ui/README.md` and `.cycles/README.md`.
  - Commit: `docs(CQR-256): record the as-built attribute pages`.
  - Result, 2026-12-11: `architecture.md` has the CQR-256 block after CQR-255's, the
    policy line pointing at `/attributes`, `manage_attributes` in Auth, and the test
    rows at 442 and 272. `product.md`, `roadmap.md` (CQR-256 implemented) and
    `.specs/README.md` (build status on `feat/manage-attributes`) describe the pages;
    `features/admin-ui/README.md` has the attribute pages' entry and ticket row;
    `.cycles/README.md` has this cycle's entry. The PR number lands in task 5.

- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/add-the-attributes-table`.
  - Move CQR-256 to In Review and link the PR.
  - Commit: `docs(CQR-256): hand off the cycle`.
  - Result, 2026-12-11: pushed `feat/manage-attributes` and opened
    [PR #55](https://github.com/qreidt/rs-feature-flags/pull/55) against
    `feat/add-the-attributes-table`, stacked on #54. CQR-256 is In Review with the PR
    linked. `roadmap.md` and `.cycles/README.md` name the PR.
