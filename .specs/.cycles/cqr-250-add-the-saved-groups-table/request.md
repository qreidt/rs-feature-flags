# Request: Add the saved_groups table and SavedGroup model

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-250](https://linear.app/cqr/issue/CQR-250/add-the-saved-groups-table-and-savedgroup-model), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 1 of 5 for feature 9, Saved groups. Created 2026-12-07. |
| **Branch**       | `feat/add-the-saved-groups-table`, cut from `main` at `001b156`, after features 7 and 8 were squash-merged. The PR targets `main`.               |
| **User framing** | "Start implementing each one of issues for this item. For each of them: create a cycle with plan.md and tasks.md, start implementing each task inside the cycle, commit after finishing each of them, create a PR pointing to the branch from the issue before it. If it's the first issue, just point to main." |
| **Type**         | Feature. A table, a model with its factory and policy, and a seeder. No page.                                                                    |
| **Size**         | Small. The ticket estimates 2 hours.                                                                                                             |
| **Blocked by**   | Nothing open. Feature 8 is merged.                                                                                                               |
| **Blocks**       | [CQR-251](https://linear.app/cqr/issue/CQR-251/list-create-edit-and-delete-saved-groups-at-saved-groups).                                       |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/RxhCj8TiNhG1uKK5QC2d1P |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

A saved group is a reusable list of IDs, like "beta testers", or a reusable set of
conditions, like "internal staff". This step stores them. Step 2 manages them, step 3
evaluates them, step 4 puts them in rules and step 5 brings them to the SDK.

## Decisions (from the ticket)

1. `saved_groups`: `id`, `key` (unique, at most 64 characters, fixed once created),
   `name` (at most 100 characters), `description` (nullable text), `kind` (`ids` or
   `conditions`), `attribute` (the attribute an ID list holds, `id` by default, unused
   by condition groups), `ids` (`jsonb` list of strings), `conditions` (`jsonb`, the
   same `Condition` list rules use) and timestamps. Bound by key.
2. An ID list holds at most 10,000 IDs, since every payload that uses the group carries
   them. Step 2's form enforces it.
3. A condition group's conditions can't use other groups. No nesting.
4. Groups aren't revisioned. A change goes live at once and lands in the audit log.
5. `SavedGroupFactory` with `ids()` and `conditions()` states. A `saved_groups` seeder
   adds `beta-testers`, ids `u_1` to `u_5` on `id`, and `internal-staff`, `email`
   contains `@example.com`.

Files from the ticket: `database/migrations/<timestamp>_create_saved_groups_table.rs`,
`src/models/saved_group.rs` and `src/models/mod.rs`, `database/seeders/mod.rs`, and
`tests/saved_groups.rs`.

## Acceptance criteria

- [ ] Keys are unique
- [ ] An ID group and a condition group each save and load, and serialize with their
      kind
- [ ] Conditions load as the same `Condition` type rules use
- [ ] The seeder adds both example groups
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
