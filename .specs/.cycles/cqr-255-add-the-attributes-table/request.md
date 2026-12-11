# Request: Add the attributes table and Attribute model

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-255](https://linear.app/cqr/issue/CQR-255/add-the-attributes-table-and-attribute-model), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 1 of 4 for feature 10, Attribute schema. Created 2026-12-07. |
| **Branch**       | `feat/add-the-attributes-table`, cut from `main` at `8c7632b`, after feature 9 was squash-merged. The PR targets `main`.                        |
| **User framing** | "Start implementing each one of issues for this item. For each of them: create a cycle with plan.md and tasks.md, start implementing each task inside the cycle, commit after finishing each of them, create a PR pointing to the branch from the issue before it. If it's the first issue, just point to main." |
| **Type**         | Feature. A table, a model with its factory and policy, and a seeder. No page.                                                                    |
| **Size**         | Small. The ticket estimates 2 hours.                                                                                                             |
| **Blocked by**   | Nothing open. Feature 9 is merged.                                                                                                               |
| **Blocks**       | [CQR-256](https://linear.app/cqr/issue/CQR-256/list-create-edit-and-archive-attributes-at-attributes).                                          |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/6y4dtg3gRzSoFdmPam8ogj |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

The schema declares the attributes apps send and their types. Step 2 manages it, step 3
builds rules from it and step 4 fills Test attributes from it.

## Decisions (from the ticket)

1. `attributes`: `id`, `key` (unique, at most 64 characters, exactly as apps send it,
   dots allowed, fixed once created), `data_type` (`string`, `number`, `boolean` or
   `enum`), `enum_values` (`jsonb` list of strings, used by `enum` only), `description`
   (nullable text), `identifier` (boolean: it names a user or account, so it can pick
   rollout buckets and back ID groups), `archived` (boolean) and timestamps. Bound by
   key.
2. A data type is fixed once created, like a flag's type, since changing it could break
   rules that use the attribute.
3. Archived attributes leave the rule builder but keep working in rules that already use
   them.
4. Nothing about evaluation changes. The schema guides the admin only, and apps may still
   send attributes it doesn't declare.
5. `AttributeFactory` with a state per type. An `attributes` seeder adds `id` (string,
   identifier), `email` (string), `country` (string), `plan` (enum: `free`, `pro`,
   `enterprise`) and `age` (number).

Files from the ticket: `database/migrations/<timestamp>_create_attributes_table.rs`,
`src/models/attribute.rs` and `src/models/mod.rs`, `database/seeders/mod.rs`, and
`tests/attributes.rs`.

## Acceptance criteria

- [ ] Keys are unique, and a key with a dot saves
- [ ] Each data type saves and loads, and an enum keeps its values in order
- [ ] The seeder adds the five example attributes
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
