# Request: Add a targeting rule

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-216](https://linear.app/cqr/issue/CQR-216/add-a-targeting-rule), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 4 of 7 for feature 3, Targeting rules. Created 2026-12-05. |
| **Branch**       | `feat/add-a-targeting-rule`, cut from `feat/show-each-environments-rules-on-the-flag-page` at `e45318d`. The PR targets that branch.             |
| **User framing** | "Start implementing each one of them. For each of them: create a cycle with plan.md and tasks.md, implement each task inside the cycle and commit after each, and create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. A nested resource with a create form.                                                                                                   |
| **Size**         | Medium. The ticket estimates 4 hours.                                                                                                            |
| **Blocked by**   | [CQR-215](https://linear.app/cqr/issue/CQR-215), in review as PR #13.                                                                           |
| **Blocks**       | [CQR-217](https://linear.app/cqr/issue/CQR-217), edit and delete a targeting rule.                                                              |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page shows them: https://claude.ai/artifact/TN2CLni1EsfjpWFw6fdqoo |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

The flag page shows rules, but the only way to make one is the seeder.

## Requested change

From the ticket:

- `src/http/handlers/flags/environments.rs` declares `pub mod rules;`.
- `src/http/handlers/flags/environments/rules.rs`: `create` and `store`, behind
  `Authenticate`. A `NewTargetingRule` input with `description`,
  `conditions: Vec<NewCondition>` and `value`.
- Routes in `src/routes/web.rs`.
- `resources/js/pages/Flags/Rules/Create.tsx` and
  `resources/js/components/targeting-rule-form.tsx`.
- The "Add rule" button in `Flags/Show.tsx`.

## Decisions (from the ticket)

1. The handlers nest under the flag and the environment, as `routing.md` nests
   resources: `GET /flags/{flag}/environments/{environment}/rules/create` and
   `POST /flags/{flag}/environments/{environment}/rules`, in
   `src/http/handlers/flags/environments/rules.rs`.
2. The form has an optional description, a list of condition rows (attribute,
   operator, value) with "Add condition" and a remove button per row, and the value to
   serve. The serve input reuses `DefaultValueInput`, so it follows the flag's type.
3. `in` and `not_in` take one value per line in a textarea. The form sends them as a
   list.
4. The form starts with one empty condition row. Removing every row is allowed, and the
   rule then matches everyone (CQR-214).
5. Validation, every error at once and next to its field (`conditions.0.attribute`):
   - attribute: required, at most 64 characters, `\A[A-Za-z_][A-Za-z0-9_-]*\z`
   - operator: one of the enum's values
   - values: exactly one, non-empty, for most operators. 1 to 100 for `in` and
     `not_in`. Numbers for the four numeric operators
   - at most 20 conditions per rule
   - the serve value fits the flag's stored type, through `FitsValueType`, from a
     `rules` hook as `EditFlag` does
6. If the flag has no `flag_environments` row in that environment yet, saving creates
   it, off. Adding a rule never turns a flag on.
7. The new rule goes last. Saving returns to the flag page.
8. Each environment block on the flag page gets an "Add rule" button.
9. The form component is shared with step 5.

## Acceptance criteria

- [ ] Saving a valid rule adds it last in that environment and returns to the flag page
- [ ] Adding a rule where the flag has no row creates the row, off
- [ ] Every invalid field shows its own error, all at once
- [ ] A serve value that doesn't fit the flag's type is rejected
- [ ] `in` with no values, or a numeric operator with text, is rejected
- [ ] Unknown flag or environment keys return 404, and guests go to `/login`
- [ ] Feature tests cover saving, the new row, each validation rule, the 404s and the
      guest redirect
- [ ] Checked in the browser: add, remove and submit condition rows for each flag type
- [ ] `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`,
      `npm run types:check`, `npm run check`, `npm test` and `npm run build` pass
