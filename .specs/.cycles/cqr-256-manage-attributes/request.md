# Request: List, create, edit and archive attributes at /attributes

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-256](https://linear.app/cqr/issue/CQR-256/list-create-edit-and-archive-attributes-at-attributes), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 2 of 4 for feature 10, Attribute schema. Created 2026-12-07. |
| **Branch**       | `feat/manage-attributes`, cut from `feat/add-the-attributes-table` at `833d599`. The PR targets that branch (PR #54).                            |
| **User framing** | "Start implementing each one of issues for this item. For each of them: create a cycle with plan.md and tasks.md, start implementing each task inside the cycle, commit after finishing each of them, create a PR pointing to the branch from the issue before it. If it's the first issue, just point to main." |
| **Type**         | Feature. A resource handler, three pages, a sidebar entry and audit events.                                                                      |
| **Size**         | Medium. The ticket estimates 4 hours.                                                                                                            |
| **Blocked by**   | [CQR-255](https://linear.app/cqr/issue/CQR-255), in review as PR #54, and feature 9's CQR-251, merged.                                          |
| **Blocks**       | [CQR-257](https://linear.app/cqr/issue/CQR-257/build-rules-from-the-attribute-schema).                                                          |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/6y4dtg3gRzSoFdmPam8ogj |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

Editors declare the attributes their apps send, with a type and a description, from one
page.

## Decisions (from the ticket)

1. `/attributes` lists key, a type badge, an Identifier badge, the description and how
   many live or draft rules and saved groups use each. Archived attributes sit in their
   own section below.
2. Everyone reads. Editors and admins write, through `AttributePolicy`.
3. Create asks for key, data type, enum values (one per line, shown for enum only),
   description and identifier. Edit can't change key or data type.
4. Archive and Unarchive replace delete for attributes in use. Delete is offered only
   when no rule or group uses the attribute.
5. Writes record `attribute.created`, `attribute.updated`, `attribute.archived`,
   `attribute.unarchived` and `attribute.deleted` in the audit log.
6. Sidebar: Attributes, after Saved groups.
7. The handler is `attributes`, with `index`, `create`, `store`, `edit`, `update` and
   `destroy`. Archiving is the `archived` field on `update`.

Files from the ticket: `src/http/handlers/attributes.rs` and
`src/http/handlers/mod.rs`, `src/models/attribute.rs`, `src/routes/web.rs`,
`resources/js/pages/Attributes/Index.tsx`, `Create.tsx` and `Edit.tsx`,
`resources/js/layouts/app-layout.tsx`, and `tests/attributes.rs`.

From the design page: with no attributes declared, the list's empty state explains that
rules still take any attribute name until the first one is added.

## Acceptance criteria

- [ ] Guests go to `/login`, viewers get a 403 on writes, and editors and admins can
      write
- [ ] An enum without values is a field error, and values are ignored for other types
- [ ] Key and data type can't change on edit
- [ ] An attribute in use can be archived but not deleted, and an unused one can be
      deleted
- [ ] Each write records its audit event
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark
- [ ] All seven gates pass
