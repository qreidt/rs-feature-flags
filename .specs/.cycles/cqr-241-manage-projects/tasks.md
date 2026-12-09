# Tasks: List, create, edit and delete projects at /projects

CQR-241. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/manage-projects`, cut from `feat/add-the-projects-table`. One commit per
task, with its checkbox update in the same commit.

- [ ] **1. List and create projects**
  - Move CQR-241 to In Progress in Linear when this task starts.
  - Write the tests for guests on the list and create routes, the list, the create
    form, creating, bad input and non-admins creating, plus `manage_projects` in
    `tests/roles.rs`, and see them fail.
  - Add `ProjectPolicy`, `auth.can.manage_projects`, `index`, `create`, `store`, their
    routes, `Projects/Index`, `Projects/Create` and the sidebar link, per approaches 1
    to 3.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-241): list and create projects`.

- [ ] **2. Edit and delete projects**
  - Write the tests for guests on the edit routes, the edit form, updating, the fixed
    key, deleting, the refused delete, non-admins editing and deleting, and unknown
    keys, and see them fail.
  - Add `edit`, `update`, `destroy`, their routes and `Projects/Edit`, per approaches 2
    and 3.
  - Check in the built-in browser as the seeded admin and editor, at 375 px and
    1280 px, light and dark: create, rename, try to delete `checkout`, delete an empty
    project, and the editor's read-only list.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-241): edit and delete projects`.

- [ ] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-241): record the as-built projects pages`.

- [ ] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/add-the-projects-table`, stacked on
    #38.
  - Move CQR-241 to In Review and link the PR.
  - Commit: `docs(CQR-241): hand off the cycle`.
