# Request: Show each environment's rules on the flag page

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-215](https://linear.app/cqr/issue/CQR-215/show-each-environments-rules-on-the-flag-page), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 3 of 7 for feature 3, Targeting rules. Created 2026-12-05. |
| **Branch**       | `feat/show-each-environments-rules-on-the-flag-page`, cut from `feat/evaluate-a-flag-for-a-users-attributes` at `5b797de`. The PR targets that branch. |
| **User framing** | "Start implementing each one of them. For each of them: create a cycle with plan.md and tasks.md, implement each task inside the cycle and commit after each, and create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. One eager load, one page section, one seeder rule.                                                                                     |
| **Size**         | Small. The ticket estimates 2.5 hours.                                                                                                           |
| **Blocked by**   | [CQR-214](https://linear.app/cqr/issue/CQR-214), in review as PR #12.                                                                           |
| **Blocks**       | [CQR-216](https://linear.app/cqr/issue/CQR-216), add a targeting rule.                                                                          |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page shows them: https://claude.ai/artifact/TN2CLni1EsfjpWFw6fdqoo |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

Rules can be stored and evaluated, but no screen shows them. An admin reading a flag
can't tell who gets what in each environment.

## Requested change

From the ticket:

- `flags::show` eager-loads each `flag_environments` row with its `targeting_rules`, in
  position order.
- `resources/js/types/index.ts` adds `Operator`, `Condition` and `TargetingRule`.
  `FlagEnvironment` gains an optional `targeting_rules`.
- `resources/js/lib/targeting-rules.ts`: `describeCondition`, the sentence for one
  condition, with a unit test table beside it.
- `Flags/Show.tsx` draws the blocks.
- The `flags` seeder adds the example rule.

## Decisions (from the ticket)

1. The Environments section becomes one block per environment: the switch, the rules
   in order, then "Everyone else gets `<default value>`".
2. A rule reads as a sentence, numbered by its place: "1. If `country` is one of `BR`,
   `PT` and `plan` is `pro`, serve `true`". The description, when there is one, sits
   under it.
3. An environment that's off still shows its rules, dimmed, with a note that apps get
   no value there.
4. An environment with no rules says "No rules. Everyone gets the default value."
5. The page loads every environment's rules in one eager load, not one query per
   environment.
6. The seeder gives `checkout-redesign` one rule in `development`: `country` is one of
   `BR`, `PT`, serve `true`.

## Acceptance criteria

- [ ] Each environment block lists its rules in position order, with their conditions
      and values
- [ ] An environment with no rules says everyone gets the default value
- [ ] An off environment still shows its rules, marked off
- [ ] `laravel db:seed` gives `checkout-redesign` one rule in `development`
- [ ] Feature tests cover the rules in the page props and their order
- [ ] `describeCondition` has a unit test row per operator
- [ ] `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`,
      `npm run types:check`, `npm run check`, `npm test` and `npm run build` pass
