# Request: Add the environments table and Environment model

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-208](https://linear.app/cqr/issue/CQR-208/add-the-environments-table-and-environment-model), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 1 of 5 for feature 2, Environments. Created 2026-12-05. |
| **Branch**       | `feat/add-the-environments-table-and-environment-model`, cut from `main` at `f1035d4` (`Merge pull request #5`). The PR targets `main`.         |
| **User framing** | "Start implementing each one of them. For each of them: create a cycle with plan.md and tasks.md, implement each task and commit after each, and open a PR pointing to the branch from the issue before it. If it's the first issue, just point to main." |
| **Type**         | Feature. One table, one model, one seeder. No UI.                                                                                                |
| **Size**         | Small. The ticket estimates 1.5 hours.                                                                                                           |
| **Blocked by**   | Nothing. Feature 1 is merged into `main`.                                                                                                        |
| **Blocks**       | [CQR-209](https://linear.app/cqr/issue/CQR-209), list and create environments.                                                                   |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page shows them: https://claude.ai/artifact/9FSBaxJSGYe3SuyWFXWMrC |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

Feature 2 gives each flag its own on/off state per environment. There is nowhere to
store environments yet.

## Requested change

From the ticket:

- Migration `create_environments_table`: `id`, `key` (unique, at most 64),
  `description` (nullable text), timestamps.
- `src/models/environment.rs`: the `Environment` model with
  `#[model(route_key = "key")]`, and `EnvironmentFactory`. Re-export from
  `src/models/mod.rs`.
- An `environments` seeder, called by `database` before `flags`, adds `development`,
  `staging` and `production` with one-line descriptions. `laravel db:seed environments`
  adds them to an existing database.

## Decisions (from the ticket)

1. An environment has a `key` and an optional `description`, like a flag. No separate
   display name.
2. Keys follow the flag key rules: lowercase letters, digits, `-`, `_` and `.`, start
   with a letter, at most 64 characters, unique. CQR-209's form enforces the format.
3. The key is fixed after creation (CQR-210), because SDK connections and evaluation
   results will refer to it.
4. Environments are listed in creation order, `id` ascending. No manual ordering in v1.
5. The migration creates an empty table. The seeder adds the three environments for
   local development. A fresh install starts with none.

## Acceptance criteria

- [ ] `laravel migrate` creates `environments` with a unique index on `key`
- [ ] The factory creates a valid environment
- [ ] A second environment with the same key fails on the unique index
- [ ] `laravel db:seed` adds the three environments, in order
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
