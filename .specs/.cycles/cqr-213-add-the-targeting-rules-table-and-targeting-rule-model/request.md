# Request: Add the targeting_rules table and TargetingRule model

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-213](https://linear.app/cqr/issue/CQR-213/add-the-targeting-rules-table-and-targetingrule-model), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 1 of 7 for feature 3, Targeting rules. Created 2026-12-05. |
| **Branch**       | `feat/add-the-targeting-rules-table-and-targeting-rule-model`, cut from `main` at `4b0f533`. The PR targets `main`.                              |
| **User framing** | "Start implementing each one of them. For each of them: create a cycle with plan.md and tasks.md, implement each task inside the cycle and commit after each, and create a PR pointing to the branch from the issue before it. If it's the first issue, just point to main." |
| **Type**         | Feature. One table and one model. No UI.                                                                                                         |
| **Size**         | Small. The ticket estimates 2 hours.                                                                                                             |
| **Blocked by**   | Nothing. Feature 2 is merged into `main`.                                                                                                        |
| **Blocks**       | [CQR-214](https://linear.app/cqr/issue/CQR-214), evaluate a flag for a user's attributes.                                                       |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page shows them: https://claude.ai/artifact/TN2CLni1EsfjpWFw6fdqoo |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

A flag can be on or off per environment, but it serves the same default value to
everyone. Feature 3 adds ordered rules, and they need somewhere to live.

## Requested change

From the ticket:

- Migration `create_targeting_rules_table`: `id`, `flag_environment_id`
  (`foreign_id(...).constrained().cascade_on_delete()`), `position` (integer),
  `description` (nullable text), `conditions` (jsonb), `value` (jsonb), timestamps, and
  an index on (`flag_environment_id`, `position`).
- `src/models/targeting_rule.rs`: the `TargetingRule` model with `#[belongs_to]
  flag_environment`, the `Condition` struct (`db::Json`), the `Operator` enum, and
  `TargetingRuleFactory`: one `country equals BR` condition serving `true`.
- `FlagEnvironment` gets `#[has_many] targeting_rules`.
- Follow `models.md` (JSON columns) and `model-relationships.md`.

## Decisions (from the ticket)

1. A rule belongs to a `flag_environments` row, as CQR-211 planned, so every
   environment has its own rules.
2. The model is `TargetingRule` in a `targeting_rules` table. `Rule` is already the
   validation rule type in the prelude, and every handler imports both. Feature 4's
   rollouts will add columns to this table.
3. A rule has a list of conditions, and all of them must match. For "or", add a second
   rule. Rules run in `position` order and the first match wins.
4. A condition is `{ attribute, operator, values }`, stored inside the rule in a
   `jsonb` column as `Vec<Condition>`.
5. `Operator` is an enum: `equals`, `not_equals`, `in`, `not_in`, `contains`,
   `greater_than`, `greater_than_or_equal`, `less_than`, `less_than_or_equal`.
6. `values` is a list of text. Most operators take one item. `in` and `not_in` take
   one or more. Step 2 defines how text compares to the attribute.
7. The value a rule serves is `jsonb`, like `default_value`. Step 4 checks it fits the
   flag's type. The type is fixed once a flag exists, so rule values can't go stale.
8. `position` is an integer. A new rule goes last. Gaps are fine. Order by `position`,
   then `id`.
9. An optional `description` holds a note such as "Brazilian pro users".
10. Turning a flag off keeps its rules. They apply again when it's turned back on.
11. Deleting the flag, the environment or the `flag_environments` row deletes its
    rules, through `cascade_on_delete`.

## Acceptance criteria

- [ ] `laravel migrate` creates `targeting_rules` with the foreign key and the position
      index
- [ ] The factory creates a rule whose conditions come back from the `jsonb` column
      unchanged
- [ ] A flag environment's `targeting_rules` load in position order
- [ ] Deleting the flag, the environment or the `flag_environments` row deletes its
      rules
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
