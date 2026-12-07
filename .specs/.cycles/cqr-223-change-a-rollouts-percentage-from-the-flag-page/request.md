# Request: Change a rollout's percentage from the flag page

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-223](https://linear.app/cqr/issue/CQR-223/change-a-rollouts-percentage-from-the-flag-page), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 4 of 4 for feature 4, Percentage rollouts. Created 2026-12-05. |
| **Branch**       | `feat/change-a-rollouts-percentage-from-the-flag-page`, cut from `feat/set-a-rollout-in-the-rule-form` at `6639fb9`. The PR targets that branch, stacked on #20. |
| **User framing** | "Start implementing each one of them. For each of them: create a cycle with plan.md and tasks.md, implement each task inside the cycle and commit after each, and create a PR pointing to the branch from the issue before it. If it's the first issue, just point to main." |
| **Type**         | Feature. A sub-resource handler and an inline control on the flag page.                                                                          |
| **Size**         | Small. The ticket estimates 2 hours.                                                                                                             |
| **Blocked by**   | [CQR-222](https://linear.app/cqr/issue/CQR-222/set-a-rollout-in-the-rule-form), in review as PR #20. This branch builds on it.                 |
| **Blocks**       | Nothing. It completes feature 4.                                                                                                                 |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page shows the inline control: https://claude.ai/artifact/9QpEGGhSsfEoDGLnrJS9GP |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

Widening a rollout means opening the rule form, which holds the conditions, the value
and the hash attribute too. The release loop of 5%, then 25%, then 100% should take one
field on the flag page.

## Requested change

From the ticket:

- `src/http/handlers/flags/environments/rules.rs` declares `pub mod rollout;`.
- `src/http/handlers/flags/environments/rules/rollout.rs`: `update`, behind
  `Authenticate`, with a `NewRollout` input holding `rollout_percentage`.
- `src/routes/web.rs`: the route.
- `resources/js/pages/Flags/Show.tsx`: the inline control on rollout rules.

## Decisions (from the ticket)

1. `PUT /flags/{flag}/environments/{environment}/rules/{rule}/rollout` is a
   sub-resource with `update` only, like `rules/{rule}/position` from CQR-218.
2. It changes only `rollout_percentage`. The conditions, value and hash attribute stay
   as they are.
3. Only rules with a rollout show the control. Turning a rollout on or off stays in the
   rule form.
4. Each rollout rule on the flag page shows a small number input with the current
   percentage and a Save button. Saving reloads the page with `preserveScroll`, like
   the move buttons.
5. Validation matches step 3: a whole number from 0 to 100, with the error under the
   input.
6. The rule must belong to the URL's flag and environment, checked with
   `ensure_rule_of`, or the request returns 404. A rule with no rollout also returns
   404, since there's no percentage to change.

## Acceptance criteria

- [ ] Saving 50 on a 25% rule changes only its percentage
- [ ] Every user in the rollout at 25% is still in at 50%, checked over 1,000 ids
      through `evaluate`
- [ ] 101, -1 and 2.5 show an error under the input
- [ ] A rule from another flag or environment returns 404
- [ ] A rule with no rollout returns 404 and shows no control
- [ ] Checked in the browser
- [ ] `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`,
      `npm run types:check`, `npm run check`, `npm test` and `npm run build` pass
