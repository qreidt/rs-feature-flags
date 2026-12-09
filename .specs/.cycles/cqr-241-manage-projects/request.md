# Request: List, create, edit and delete projects at /projects

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-241](https://linear.app/cqr/issue/CQR-241/list-create-edit-and-delete-projects-at-projects), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 8 of 10 for feature 7, Projects and roles. Created 2026-12-07. |
| **Branch**       | `feat/manage-projects`, cut from `feat/add-the-projects-table` at `8ea754b`. The PR targets that branch, stacked on #38. |
| **User framing** | Same request as [CQR-234](../cqr-234-add-a-role-to-every-user/request.md): one cycle per feature 7 ticket, a commit per task, and a PR against the previous ticket's branch. |
| **Type**         | Feature. A policy, a resource handler, three pages and a sidebar link.                                                                           |
| **Size**         | Medium. The ticket estimates 4 hours.                                                                                                            |
| **Blocked by**   | [CQR-240](https://linear.app/cqr/issue/CQR-240/add-the-projects-table-and-project-model), in review as PR #38.                                  |
| **Blocks**       | [CQR-242](https://linear.app/cqr/issue/CQR-242), flags in projects.                                                                              |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/YLTcGqkmvYqBpLJ4Pgn55f |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

Projects exist in the database (CQR-240), but nobody can see or change them.

## Requested change

Admins manage projects from the sidebar. Everyone else can read them.

## Decisions (from the ticket)

1. `/projects` lists name, key, description and the number of flags, by name. With
   none, the shared `EmptyState` points to the create form.
2. Create and edit forms follow the environment forms: key (create only, a slug), name
   and description.
3. Delete sits behind a dialog that names the project. A project with flags shows "Move
   or delete its N flags first" instead of the button.
4. `ProjectPolicy`: everyone reads, admins create, update and delete.
5. Each row's flag count links to the flags list filtered to that project, which step 9
   adds.
6. Sidebar: Projects, between Flags and Environments.
7. The handler is `projects`, with `index`, `create`, `store`, `edit`, `update` and
   `destroy`.

The design page adds: the button "Create project", the column headers Name, Key,
Description and Flags, counts as "3 flags", "1 flag" and "0 flags", the dialog title
"Delete {name}?", and in it "Move or delete what uses it first:" with the count, and a
Close button. Editors and viewers see the list without Create, Edit or Delete.

Files from the ticket: `src/http/handlers/projects.rs` and `mod.rs`,
`src/models/project.rs`, `src/routes/web.rs`, `Projects/Index.tsx`, `Create.tsx` and
`Edit.tsx`, `app-layout.tsx` and `tests/projects.rs`.

## Acceptance criteria

- [ ] Every `/projects` route redirects to `/login` when signed out
- [ ] An admin creates, renames and deletes a project, and editors and viewers get a 403 from each write
- [ ] A duplicate or malformed key is a field error, and the key can't change on edit
- [ ] A project with flags can't be deleted, and the page says why
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark
- [ ] All seven gates pass
