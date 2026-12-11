# Request: List, create, edit and delete saved groups at /saved-groups

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-251](https://linear.app/cqr/issue/CQR-251/list-create-edit-and-delete-saved-groups-at-saved-groups), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 2 of 5 for feature 9, Saved groups. Created 2026-12-07. |
| **Branch**       | `feat/manage-saved-groups`, cut from `feat/add-the-saved-groups-table` at `71e364c`. The PR targets that branch, stacked on #49.                 |
| **User framing** | "Start implementing each one of issues for this item. For each of them: create a cycle with plan.md and tasks.md, start implementing each task inside the cycle, commit after finishing each of them, create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. A resource handler, three pages, a shared component and a sidebar item.                                                                 |
| **Size**         | Medium. The ticket estimates 5 hours.                                                                                                            |
| **Blocked by**   | [CQR-250](https://linear.app/cqr/issue/CQR-250/add-the-saved-groups-table-and-savedgroup-model), PR #49, and feature 8's CQR-249, merged.        |
| **Blocks**       | [CQR-252](https://linear.app/cqr/issue/CQR-252/evaluate-rules-that-use-saved-groups), and feature 10's CQR-256.                                  |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/RxhCj8TiNhG1uKK5QC2d1P |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

Editors keep reusable groups in one place, and see which flags depend on each.

## Decisions (from the ticket)

1. `/saved-groups` lists name, key, kind and size, such as "1,204 IDs" or "2
   conditions". Everyone reads. Editors and admins write, through `SavedGroupPolicy`.
2. The create form picks the kind, fixed afterwards. An ID list is a textarea taking one
   ID per line or comma-separated IDs, trimmed and de-duplicated on save, with a live
   count and the 10,000 limit. A condition group reuses the rule form's condition
   editor.
3. Each group's edit page has "Used by": every flag and environment whose live revision
   or open draft has a rule using the group.
4. Delete is refused while any live or draft rule uses the group, and the dialog lists
   them.
5. Writes record `saved_group.created`, `saved_group.updated` and `saved_group.deleted`
   in the audit log.
6. Sidebar: Saved groups, after Projects.
7. The handler is `saved_groups`, with `index`, `create`, `store`, `edit`, `update` and
   `destroy`.

From the design page: viewers see the list and the edit page read-only, and each row
opens the edit page.

Files from the ticket: `src/http/handlers/saved_groups.rs` and `mod.rs`,
`src/models/saved_group.rs`, `src/routes/web.rs`, `SavedGroups/Index.tsx`,
`Create.tsx` and `Edit.tsx`, `resources/js/components/` (the condition editor, moved out
of the rule form so both can use it), `layouts/app-layout.tsx`, and
`tests/saved_groups.rs`.

## Acceptance criteria

- [ ] Guests go to `/login`, viewers get a 403 on writes, and editors and admins can
      write
- [ ] Pasted IDs are trimmed and de-duplicated, and more than 10,000 is a field error
- [ ] A condition group validates its conditions as the rule form does
- [ ] The kind and key can't change on edit
- [ ] "Used by" lists live and draft rules, and delete is refused while there are any
- [ ] Each write records its audit event
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark
- [ ] All seven gates pass
