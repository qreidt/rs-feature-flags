# Request: Bucket users into rollouts during evaluation

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-221](https://linear.app/cqr/issue/CQR-221/bucket-users-into-rollouts-during-evaluation), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 2 of 4 for feature 4, Percentage rollouts. Created 2026-12-05. |
| **Branch**       | `feat/bucket-users-into-rollouts-during-evaluation`, cut from `feat/add-rollout-columns-to-targeting-rules` at `3020d9d`. The PR targets that branch, stacked on #18. |
| **User framing** | "Start implementing each one of them. For each of them: create a cycle with plan.md and tasks.md, implement each task inside the cycle and commit after each, and create a PR pointing to the branch from the issue before it. If it's the first issue, just point to main." |
| **Type**         | Feature. Pure evaluation logic, its fixtures, and the handler that builds the definition. No UI.                                                 |
| **Size**         | Medium. The ticket estimates 3 hours.                                                                                                            |
| **Blocked by**   | [CQR-220](https://linear.app/cqr/issue/CQR-220/add-rollout-columns-to-targeting-rules), in review as PR #18. This branch builds on it.          |
| **Blocks**       | [CQR-222](https://linear.app/cqr/issue/CQR-222/set-a-rollout-in-the-rule-form), and feature 6's CQR-229, which also changes `definition`.       |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page shows them with real buckets: https://claude.ai/artifact/9QpEGGhSsfEoDGLnrJS9GP |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

CQR-220 stores a rollout percentage on each rule, but `evaluate` ignores it: a rule
still serves every user who matches its conditions.

## Requested change

From the ticket:

- `src/evaluation.rs`: `FlagDefinition` gets `key: String`. `RuleDefinition` gets
  `rollout: Option<Rollout>`, with `#[serde(default)]` so rules without one need no
  field. `Rollout` has `percentage` and `hash_attribute`. Add `bucket` and the FNV-1a
  helper.
- `src/http/handlers/flags/evaluations.rs`: `definition` passes the flag key and each
  rule's rollout.
- `tests/fixtures/evaluation-cases.json`: add `"key"` to every existing case. New
  cases: 0% serves nobody, 100% serves everyone, a user inside, a user outside who
  falls through to the next rule, a user outside who gets the default, a missing and a
  `null` hash attribute, a numeric `id` hashed as its text, and a custom hash attribute
  such as `company_id`.
- `tests/fixtures/bucket-cases.json`: fixed `{ "key", "value", "bucket" }` cases.
  Feature 5's SDK tests read this file too. For the key `checkout-redesign`: `u_8121`
  102, `u_2077` 2822, `u_1` 3171, `u_1842` 5000, `u_5310` 7866, `42` 3334, `true` 3149.
- `tests/evaluation.rs`: runs the bucket cases, plus a distribution test and a
  widening test.

## Decisions (from the ticket)

1. A rule checks its conditions first, then its rollout. A user who matches but falls
   outside the percentage moves on to the next rule, and then to the default value. The
   reason stays `rule` with the rule's id, so `Evaluation` and its JSON don't change.
2. The bucket is a number from 0 to 9,999: `first = fnv1a32("{flag_key}:{value}")` over
   the UTF-8 bytes, then `bucket = fnv1a32(first as decimal text) % 10_000`.
3. FNV-1a 32-bit uses offset basis `2166136261` and prime `16777619`. Hashing twice, as
   GrowthBook's v2 hash does, spreads sequential ids such as `u_1`, `u_2` evenly.
4. A user is in the rollout when `bucket < percentage * 100`. Raising the percentage
   only adds users, and lowering it removes the ones added last.
5. The flag key is the seed. Keys are fixed once a flag exists and can't contain `:`,
   so the input is unambiguous and buckets never move. A user gets the same bucket in
   every environment and in every rollout rule of the same flag.
6. The hash attribute's value is the same text conditions compare: a string as is, a
   number as JSON prints it, a boolean as `true` or `false`. A missing or `null`
   attribute, an array or an object skips the rule.
7. `bucket(flag_key, value)` is public, so feature 5's SDK can port it and check
   against the same numbers.
8. 10,000 buckets leave room for steps like 0.5% later without moving anyone.

## Acceptance criteria

- [ ] Every evaluation case and bucket case passes
- [ ] A user outside the rollout falls through to the next rule, then the default
- [ ] A missing or `null` hash attribute skips the rule
- [ ] Ids `u_1` to `u_10000` at 25% put between 24% and 26% of users in
- [ ] Every user in at 25% is still in at 50%
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
