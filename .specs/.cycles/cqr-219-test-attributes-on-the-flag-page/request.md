# Request: Test attributes on the flag page

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-219](https://linear.app/cqr/issue/CQR-219/test-attributes-on-the-flag-page), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 7 of 7 for feature 3, Targeting rules. Created 2026-12-05. |
| **Branch**       | `feat/test-attributes-on-the-flag-page`, cut from `feat/reorder-targeting-rules` at `3b0adf0`. The PR targets that branch.                      |
| **User framing** | "Start implementing each one of them. For each of them: create a cycle with plan.md and tasks.md, implement each task inside the cycle and commit after each, and create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. A sub-resource that saves nothing and returns flash data.                                                                               |
| **Size**         | Small to medium. The ticket estimates 3 hours.                                                                                                   |
| **Blocked by**   | [CQR-218](https://linear.app/cqr/issue/CQR-218), in review as PR #16.                                                                           |
| **Blocks**       | Nothing. It is the last step of feature 3.                                                                                                       |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page shows them: https://claude.ai/artifact/TN2CLni1EsfjpWFw6fdqoo |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

An admin can write rules but can't see what they do for a given user without an app
that calls the flag.

## Requested change

From the ticket:

- `src/http/handlers/flags.rs` declares `pub mod evaluations;`.
- `src/http/handlers/flags/evaluations.rs`: `store`, behind `Authenticate`. An
  `EvaluateFlag` input with `attributes` (text). It loads every environment with the
  flag's rows and rules, evaluates, and calls `inertia.flash("evaluations", ...)`.
- The section and results in `Flags/Show.tsx`, reading `usePage().flash`.
- `resources/js/types/index.ts` adds `Evaluation`.

## Decisions (from the ticket)

1. A "Test attributes" section on the flag page: a monospace textarea for a JSON object
   and an Evaluate button.
2. It posts to `POST /flags/{flag}/evaluations`, a sub-resource with `store` only.
   Nothing is saved.
3. The handler runs CQR-214's `evaluate` for every environment and returns to the flag
   page with the results as Inertia flash data. Attributes stay out of the URL and the
   server logs, since they can hold user ids or emails.
4. The results list each environment with its value and reason: "Off", "Rule 2" or
   "Default value".
5. Text that isn't a JSON object is a validation error on the field.
6. The textarea keeps what the admin typed after evaluating.

## Acceptance criteria

- [ ] Evaluating shows one result per environment with its value and reason
- [ ] An off environment shows "Off" even when a rule would match
- [ ] The seeded rule serves `true` in `development` for `{"country": "BR"}` and the
      default for `{"country": "US"}`
- [ ] Text that isn't a JSON object shows an error on the field
- [ ] Nothing is written to the database
- [ ] Feature tests cover the flashed results, each reason and the error
- [ ] Checked in the browser
- [ ] `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`,
      `npm run types:check`, `npm run check`, `npm test` and `npm run build` pass
