# Request: Add rollout columns to targeting_rules

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-220](https://linear.app/cqr/issue/CQR-220/add-rollout-columns-to-targeting-rules), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 1 of 4 for feature 4, Percentage rollouts. Created 2026-12-05. |
| **Branch**       | `feat/add-rollout-columns-to-targeting-rules`, cut from `origin/main` at `444a3fd`. The PR targets `main`.                                     |
| **User framing** | "Start implementing each one of them. For each of them: create a cycle with plan.md and tasks.md, implement each task inside the cycle and commit after each, and create a PR pointing to the branch from the issue before it. If it's the first issue, just point to main." |
| **Type**         | Feature. A forward migration and model fields. No UI and no evaluation.                                                                         |
| **Size**         | Small. The ticket estimates 1.5 hours.                                                                                                           |
| **Blocked by**   | Nothing. Feature 3 is merged into `main` as PRs #11 to #17.                                                                                     |
| **Blocks**       | [CQR-221](https://linear.app/cqr/issue/CQR-221/bucket-users-into-rollouts-during-evaluation).                                                   |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page shows them: https://claude.ai/artifact/9QpEGGhSsfEoDGLnrJS9GP |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

A targeting rule serves its value to every user who matches its conditions. There's
nowhere to store "only 25% of them".

## Requested change

From the ticket:

- Migration `add_rollout_to_targeting_rules_table` (`make:migration` scaffolds the
  `alter` block): `rollout_percentage` (nullable integer) and `hash_attribute` (string,
  default `'id'`). Follow `migrations.md` and `schema.md`.
- `TargetingRule` gets `rollout_percentage: Option<i32>` and `hash_attribute: String`.
- `TargetingRuleFactory` gets a `rollout(percentage)` state. The default definition has
  no rollout.

## Decisions (from the ticket)

1. A rollout is part of a targeting rule, as CQR-213 planned. A rule has its conditions
   plus an optional percentage. There's no separate rollout model.
2. `rollout_percentage` is a nullable integer from 0 to 100. `null` means no rollout:
   every user who matches the conditions gets the value. `0` is a paused rollout that
   serves nobody.
3. `hash_attribute` names the attribute that picks a user's bucket. It defaults to `id`
   and is only read when `rollout_percentage` is set.
4. A new forward migration alters the table. Feature 3's migration is merged, so it
   stays as it is.
5. Existing rules get `null` and `id`, so they behave exactly as before.

## Acceptance criteria

- [ ] `laravel migrate` adds both columns to `targeting_rules`
- [ ] A rule created without a rollout reads back with no percentage and
      `hash_attribute = "id"`
- [ ] The factory's `rollout(25)` state saves and reads back 25
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
