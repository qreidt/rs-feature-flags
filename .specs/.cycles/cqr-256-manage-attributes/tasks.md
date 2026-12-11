# Tasks: List, create, edit and archive attributes at /attributes

CQR-256. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/manage-attributes`, cut from `feat/add-the-attributes-table`. One commit
per task, with its checkbox update in the same commit.

- [ ] **1. Count each attribute's uses**
  - Move CQR-256 to In Progress in Linear when this task starts.
  - Write the uses test of approach 5 against `AttributeUse::all()` and see it fail.
  - Add `AttributeUse`, per approach 1.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-256): count each attribute's uses`.

- [ ] **2. Serve `/attributes`**
  - Write the handler tests of approach 5, the roles and audit log ones too, and see
    them fail.
  - Add the handler, routes, audit subject and link, and `manage_attributes`, per
    approaches 2 and 3.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-256): serve /attributes`.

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
