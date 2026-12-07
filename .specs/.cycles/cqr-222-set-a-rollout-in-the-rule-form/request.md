# Request: Set a rollout in the rule form

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-222](https://linear.app/cqr/issue/CQR-222/set-a-rollout-in-the-rule-form), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 3 of 4 for feature 4, Percentage rollouts. Created 2026-12-05. |
| **Branch**       | `feat/set-a-rollout-in-the-rule-form`, cut from `feat/bucket-users-into-rollouts-during-evaluation` at `0a5b7b0`. The PR targets that branch, stacked on #19. |
| **User framing** | "Start implementing each one of them. For each of them: create a cycle with plan.md and tasks.md, implement each task inside the cycle and commit after each, and create a PR pointing to the branch from the issue before it. If it's the first issue, just point to main." |
| **Type**         | Feature. Input validation, the rule form, the flag page's rule sentence and the seeder.                                                         |
| **Size**         | Medium. The ticket estimates 3 hours.                                                                                                            |
| **Blocked by**   | [CQR-221](https://linear.app/cqr/issue/CQR-221/bucket-users-into-rollouts-during-evaluation), in review as PR #19. This branch builds on it.    |
| **Blocks**       | [CQR-223](https://linear.app/cqr/issue/CQR-223/change-a-rollouts-percentage-from-the-flag-page).                                                |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page shows the form and the flag page: https://claude.ai/artifact/9QpEGGhSsfEoDGLnrJS9GP |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

Evaluation buckets users into a rule's rollout since CQR-221, but an admin can't set
one: the rule form has no percentage, and the flag page doesn't show it.

## Requested change

From the ticket:

- `src/http/handlers/flags/environments/rules.rs`: the new input fields, their
  validation, and saving them in `store` and `update`.
- `resources/js/components/targeting-rule-form.tsx`: the switch and both fields, filled
  from the rule when editing.
- `resources/js/lib/targeting-rules.ts`: the rollout wording, with a unit test.
- `resources/js/pages/Flags/Show.tsx`: the rollout in the rule sentence.
- `resources/js/types/index.ts`: `TargetingRule` gets `rollout_percentage` and
  `hash_attribute`.
- `database/seeders/mod.rs`: the 50% rule.

## Decisions (from the ticket)

1. The rule form gets a "Roll out to a percentage of users" switch below the
   conditions. When it's on, the form shows a Percentage, a whole number from 0 to 100
   with a `%` suffix, and "Bucket users by", an attribute name, `id` by default, with
   the same rules as a condition's attribute.
2. Turning the switch off saves no percentage and resets the hash attribute to `id`.
3. `NewTargetingRule` gets `rollout_percentage` (optional, a whole number from 0 to 100)
   and `hash_attribute` (required when a percentage is set, same regex and 64-character
   limit as a condition's attribute). The percentage error reads "Enter a whole number
   from 0 to 100."
4. The rule sentence on the flag page ends with the rollout: "If country is one of BR,
   PT, serve true to 25% of users by id". A rule with no conditions reads "25% of users
   by id get true".
5. Test attributes from CQR-219 needs no change. It already shows the rule that served
   the value, so a user outside the rollout shows the next rule or "Default value".
6. The seeder adds a second rule in `development` with no conditions, serving `true`
   to 50% of users by `id`, for the browser check.

## Acceptance criteria

- [ ] Adding and editing a rule saves its percentage and hash attribute
- [ ] Turning the switch off saves no rollout
- [ ] 101, -1, 2.5 and a blank hash attribute show errors on their fields
- [ ] The flag page shows "25% of users by id" on a rollout rule
- [ ] Test attributes shows the rollout rule for a user inside it, and the next rule
      or default for a user outside
- [ ] Feature tests cover saving, editing and each validation error
- [ ] Checked in the browser
- [ ] `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`,
      `npm run types:check`, `npm run check`, `npm test` and `npm run build` pass
