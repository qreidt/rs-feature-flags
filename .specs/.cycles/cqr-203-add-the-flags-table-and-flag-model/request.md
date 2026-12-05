# Request: Add the flags table and Flag model

|                  |                                                                                                                                                                  |
|------------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-203](https://linear.app/cqr/issue/CQR-203/add-the-flags-table-and-flag-model), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 1 of 5 for feature 1, Feature flags. Created 2026-12-05. |
| **Branch**       | `feat/add-the-flags-table-and-flag-model`, cut from `main` at `ebd2ff2`.                                                                                         |
| **User framing** | "Start implementing each one of them. For each of them: create a cycle with plan.md and tasks.md, implement each task and commit after each, and open a PR against the branch of the issue before it, or `main` for the first." |
| **Type**         | Feature. Data layer only, no routes or pages.                                                                                                                    |
| **Size**         | Small. The ticket estimates 2 hours.                                                                                                                             |
| **Blocked by**   | Nothing.                                                                                                                                                         |
| **Blocks**       | [CQR-204](https://linear.app/cqr/issue/CQR-204), the flags list.                                                                                                 |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05 when the five feature 1 tickets were drafted.                               |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

Feature 1 needs somewhere to store flags. The database has only `users`, `cache` and
`jobs`.

## Requested change

From the ticket:

- Migration `create_flags_table`: `id`, `key` (unique), `value_type`, `description`
  (nullable text), `default_value` (`jsonb`), timestamps.
- `src/models/flag.rs`: the `Flag` model, the `ValueType` enum and `FlagFactory` with
  one state per type, re-exported from `src/models/mod.rs`.
- `ValueType::parse`: turns submitted text into a typed JSON value or rejects it.
  `"true"` and `"false"` for boolean, any finite number for number, any text for
  string, valid JSON for json.

## Decisions (from the ticket)

1. `value_type` is an enum column with four variants: `boolean`, `string`, `number` and
   `json`.
2. `default_value` is a `jsonb` column holding the typed value, so one column fits all
   four types.
3. Keys are unique across the app: lowercase letters, digits, `-`, `_` and `.`,
   starting with a letter, at most 64 characters. The create form (CQR-206) enforces
   the format.
4. Key and type are fixed after creation (CQR-207).

## Acceptance criteria

- [ ] `laravel migrate` creates `flags` with a unique index on `key`
- [ ] The factory creates a valid flag of each type
- [ ] A table test covers `ValueType::parse`: `"true"` becomes `true` for boolean,
      `"abc"` fails for number, `"{bad"` fails for json, any text passes for string
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
