# Tasks: List, create, edit and delete projects at /projects

CQR-241. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/manage-projects`, cut from `feat/add-the-projects-table`. One commit per
task, with its checkbox update in the same commit.

- [x] **1. List and create projects**
  - Move CQR-241 to In Progress in Linear when this task starts.
  - Write the tests for guests on the list and create routes, the list, the create
    form, creating, bad input and non-admins creating, plus `manage_projects` in
    `tests/roles.rs`, and see them fail.
  - Add `ProjectPolicy`, `auth.can.manage_projects`, `index`, `create`, `store`, their
    routes, `Projects/Index`, `Projects/Create` and the sidebar link, per approaches 1
    to 3.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-241): list and create projects`.
  - Result, 2026-12-09: CQR-241 moved to In Progress. Seven new tests in
    `tests/projects.rs` failed first, then passed: guests sent to sign in from the list,
    the form and the store, the list by name with `flags_count` for a viewer and
    without the flags themselves, an empty list, the create form, creating with a
    description and with an empty one saved as null, the environment key's seven bad
    cases plus a missing and a long name with nothing saved, and editors and viewers
    reading the list but getting 403 from the form and the store. `tests/roles.rs`'
    shared-abilities test checks `manage_projects` per role and for a guest; that run
    stopped at the projects failures, so its own red wasn't seen. Built as planned:
    `ProjectPolicy`, `auth.can.manage_projects`, `projects::index`, `create` and
    `store`, `Projects/Index` with the count linking to `/flags?project={key}` above
    the admin's row link, `Projects/Create`, the `Project` type and a Projects sidebar
    link with `FolderIcon`. `cargo test` passes 300, 7 new; `clippy`, `fmt --check`,
    `types:check` and `check` are clean. The browser check comes with task 2.

- [x] **2. Edit and delete projects**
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
  - Result, 2026-12-09: seven new tests. Six failed first; the unknown-keys test
    passed before the routes existed, since an unknown path is already a 404, and now
    covers the bound routes. Built as planned: `edit` with `load_count`, `update`
    through `EditProject`, which has no key field, and `destroy`, which answers a
    project with flags with a `project` error, "Move or delete its 3 flags first." (or
    "its 1 flag"). `Projects/Edit` shows that error above the form for the case where
    a flag joins after the page loaded; that banner wasn't seen in the browser, only
    the test covers the server side. Browser, as the seeded admin: a duplicate key
    showed "The key has already been taken." with the input kept; `onboarding` was
    created, listed by name with "0 flags", renamed with the key unchanged, and
    deleted from a 375 px dark dialog titled "Delete Onboarding flow?". `checkout`'s
    dialog lists "1 flag" as a link and offers only Close. At 1280 px the count link
    wins over the row link and the name opens the edit form; at 375 px the table
    scrolls inside its box and the page stays 375 px wide. Checked light and dark at
    both sizes. As the seeded editor: Projects in the sidebar, no Create, no row links,
    the count link kept, and the edit URL a 403. Gates: `cargo test` 307, `clippy`,
    `fmt --check`, `types:check`, `check`, `npm test` 555 and `build` all pass.

- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-241): record the as-built projects pages`.
  - Result, 2026-12-09: all six updated. `architecture.md` gains a CQR-241 block under
    the CQR-240 one, the sidebar's full nav (it still listed five items, without Users
    since CQR-237), the later `auth.can` keys, and the test count, 307.
    `admin-ui/README.md` describes the pages, the counts and both dialog states.
    `roadmap.md` marks CQR-241 in review as PR #39, the number `gh` gives next.

- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/add-the-projects-table`, stacked on
    #38.
  - Move CQR-241 to In Review and link the PR.
  - Commit: `docs(CQR-241): hand off the cycle`.
  - Result, 2026-12-09: pushed `feat/manage-projects` and opened
    [PR #39](https://github.com/qreidt/rs-feature-flags/pull/39) against
    `feat/add-the-projects-table`, its body saying it is stacked on #38 and that the
    refused-delete banner wasn't seen in the browser. CQR-241 is In Review with the PR
    linked.
