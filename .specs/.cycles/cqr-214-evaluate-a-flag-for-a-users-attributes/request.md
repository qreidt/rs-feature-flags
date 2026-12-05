# Request: Evaluate a flag for a user's attributes

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-214](https://linear.app/cqr/issue/CQR-214/evaluate-a-flag-for-a-users-attributes), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 2 of 7 for feature 3, Targeting rules. Created 2026-12-05. |
| **Branch**       | `feat/evaluate-a-flag-for-a-users-attributes`, cut from `feat/add-the-targeting-rules-table-and-targeting-rule-model` at `adbc74a`. The PR targets that branch. |
| **User framing** | "Start implementing each one of them. For each of them: create a cycle with plan.md and tasks.md, implement each task inside the cycle and commit after each, and create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. One pure function and its test cases. No UI, no database.                                                                              |
| **Size**         | Small. The ticket estimates 3 hours.                                                                                                             |
| **Blocked by**   | [CQR-213](https://linear.app/cqr/issue/CQR-213), for `Condition` and `Operator`. In review as PR #11.                                           |
| **Blocks**       | [CQR-215](https://linear.app/cqr/issue/CQR-215), show each environment's rules on the flag page.                                                |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page shows them: https://claude.ai/artifact/TN2CLni1EsfjpWFw6fdqoo |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

Rules can be stored, but nothing decides what a user gets from them. Step 7 shows the
answer in the admin, and features 5 and 6 serve it to apps, so all three need one
function with one set of answers.

## Requested change

From the ticket:

- `src/evaluation.rs`: `evaluate(...)`, `Evaluation` and `Reason`, declared in
  `src/lib.rs`.
- `tests/fixtures/evaluation-cases.json`: each case has attributes, the on state,
  rules, the default value, and the expected value and reason. Cover every operator,
  missing and `null` attributes, numbers compared as text, numeric operators on text,
  arrays, first match wins, a rule with no conditions, off, and default.
- `tests/evaluation.rs` runs every case.

## Decisions (from the ticket)

1. Order of checks: no `flag_environments` row, or `enabled = false`, is **off**, with
   no value, and apps use their own default. Otherwise the first rule whose conditions
   all match serves its value. When no rule matches, the flag's default value.
2. The result is an `Evaluation` with the value (or none) and a reason: `off`, `rule`
   with the rule's id, or `default`. It serializes to JSON for step 7 and feature 6.
3. A rule with no conditions matches everyone. It's how an admin serves one value to a
   whole environment.
4. Attributes are the top-level keys of a JSON object, such as `id`, `country` or
   `plan`. No nested paths in v1. A dot in a name is part of the name.
5. A missing or `null` attribute fails every condition, `not_equals` and `not_in`
   included. A rule never targets a user the app didn't describe.
6. Comparison is on text. A string attribute is used as is, a number as JSON prints it
   (`10`, `2.5`), a boolean as `true` or `false`. Arrays and objects fail every
   condition.
   - `equals`, `not_equals`, `in` and `not_in` compare exact text, case-sensitive.
   - `contains` is a substring check.
   - `greater_than`, `greater_than_or_equal`, `less_than` and `less_than_or_equal` read
     both sides as numbers, and fail when either side isn't one.
7. The function takes plain values, not database rows: whether the flag is on, each
   rule's id, conditions and value in order, the default value and the attributes. No
   database, no async. Tests need no database, and feature 5's TypeScript SDK can port
   it line for line.
8. The test cases live in `tests/fixtures/evaluation-cases.json`. Feature 5's SDK tests
   read the same file, so both sides agree.

## Acceptance criteria

- [ ] Every case in the fixture passes
- [ ] Off returns no value, whatever the rules say
- [ ] The first matching rule wins, in position order
- [ ] A missing or `null` attribute fails every operator
- [ ] Numeric operators fail when either side isn't a number
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
