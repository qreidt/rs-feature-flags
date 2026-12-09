# Request: Put flags in projects and filter the flags list

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-242](https://linear.app/cqr/issue/CQR-242/put-flags-in-projects-and-filter-the-flags-list), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 9 of 10 for feature 7, Projects and roles. Created 2026-12-07. |
| **Branch**       | `feat/flags-in-projects`, cut from `feat/manage-projects` at `36241db`. The PR targets that branch, stacked on #39. |
| **User framing** | Same request as [CQR-234](../cqr-234-add-a-role-to-every-user/request.md): one cycle per feature 7 ticket, a commit per task, and a PR against the previous ticket's branch. |
| **Type**         | Feature. A form field, a list filter and a line on the flag page.                                                                                |
| **Size**         | Small to medium. The ticket estimates 3 hours.                                                                                                   |
| **Blocked by**   | [CQR-241](https://linear.app/cqr/issue/CQR-241/list-create-edit-and-delete-projects-at-projects), in review as PR #39.                           |
| **Blocks**       | [CQR-243](https://linear.app/cqr/issue/CQR-243), scoping connections and keys to a project.                                                      |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/YLTcGqkmvYqBpLJ4Pgn55f |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

A flag can belong to a project (CQR-240), and `/projects` links each project's flag
count to `/flags?project={key}` (CQR-241), but nothing sets a flag's project and the
flags list ignores the filter.

## Requested change

Editors choose a flag's project, and anyone can narrow the flags list to one project.

## Decisions (from the ticket)

1. The flag create and edit forms get an optional Project select, "No project" first.
   Unlike key and type, the project can change.
2. The flags list gets a Project column and a filter select: "All projects", each
   project, and "No project". The choice lives in the URL, `/flags?project=checkout`
   or `/flags?project=none`, through a `Query` struct, so a filtered list can be
   shared. An unknown project key shows an empty list with "No project called {key}".
3. The flag page shows the project under the title, linking to the filtered list.
4. Moving a flag to another project changes nothing for apps until step 10 scopes
   connections and keys.

Files from the ticket: `src/http/handlers/flags.rs`, `Flags/Index.tsx`, `Create.tsx`,
`Edit.tsx` and `Show.tsx`, and `tests/flags.rs`.

## Acceptance criteria

- [ ] A flag saves with a project or with none, and its project can change on edit
- [ ] An unknown project is a field error
- [ ] `/flags?project=checkout` lists only that project's flags, `?project=none` only flags without one, and no filter lists all
- [ ] The flag page links to its project's list
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark
- [ ] All seven gates pass
