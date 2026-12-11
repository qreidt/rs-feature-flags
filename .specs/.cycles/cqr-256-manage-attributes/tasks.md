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

- [ ] **3. Build the pages**
  - Write the `describeUse` and audit sentence Vitest rows and see them fail.
  - Add the types, `describeUse`, `DataTypeBadge`, `AttributeForm`, the three pages,
    the sidebar entry and the audit filter, per approaches 3 and 4.
  - Check in the built-in browser at 375 px and 1280 px, light and dark: the list, the
    empty state, create, edit, archive, unarchive and delete, as an editor and a viewer.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-256): manage attributes from the admin`.

- [ ] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `features/admin-ui/README.md` and `.cycles/README.md`.
  - Commit: `docs(CQR-256): record the as-built attribute pages`.

- [ ] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/add-the-attributes-table`.
  - Move CQR-256 to In Review and link the PR.
  - Commit: `docs(CQR-256): hand off the cycle`.
