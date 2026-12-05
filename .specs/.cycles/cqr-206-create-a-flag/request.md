# Request: Create a flag

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-206](https://linear.app/cqr/issue/CQR-206/create-a-flag), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 4 of 5 for feature 1, Feature flags. Created 2026-12-05. |
| **Branch**       | `feat/create-a-flag`, cut from `feat/show-a-flag` at `e707cab` (`docs(CQR-205): hand off the cycle`). The PR targets that branch.               |
| **User framing** | "Start implementing each one of them. For each of them: create a cycle with plan.md and tasks.md, implement each task and commit after each, and open a PR against the branch of the issue before it." |
| **Type**         | Feature. Two routes, one form page.                                                                                                              |
| **Size**         | Medium. The ticket estimates 3 hours.                                                                                                            |
| **Blocked by**   | [CQR-205](https://linear.app/cqr/issue/CQR-205), the flag page. In review as PR #3.                                                              |
| **Blocks**       | [CQR-207](https://linear.app/cqr/issue/CQR-207), edit and delete a flag.                                                                         |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05.                                                            |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

Flags exist only through the seeder and factories. The list's "Create flag" button
404s.

## Requested change

From the ticket:

- `flags::create` (`GET /flags/create`) and `flags::store` (`POST /flags`) behind
  `Authenticate`. `/flags/create` must win over `/flags/{key}`.
- An input struct taken as `Valid<..>`, with `#[laravel::input(fills = Flag)]` for
  `key` (`required`, `regex`, `max_length(64)`, `unique(Flag::key)`), `value_type` and
  `description`. The default value arrives as text, so the handler parses it with
  `ValueType::parse` and sets the column. A mismatch is an error on `default_value`,
  added with `invalid!`.
- `resources/js/pages/Flags/Create.tsx` on `AppLayout`, with a Catalyst `Fieldset` and
  Inertia's `<Form>`.
- After saving, redirect to `/flags/{key}`.

## Decisions (from the ticket)

1. Keys use lowercase letters, digits, `-`, `_` and `.`, start with a letter, and are
   at most 64 characters.
2. The key `create` is reserved, because `/flags/create` is the form.
3. The default value input follows the selected type: a `Switch` for boolean, an
   `Input` for string, a number `Input` for number and a `Textarea` for json. A new
   flag starts as a boolean set to `false`.

## Acceptance criteria

- [ ] `GET /flags/create` renders the form, linked from the list's "Create flag" button
- [ ] A valid submission creates the flag and redirects to its page
- [ ] Each of these shows an error on its field: a bad key format, the reserved key
      `create`, a duplicate key, and a default value that doesn't match the type
- [ ] Changing the type swaps the default value input
- [ ] Feature tests cover the success case and each error
- [ ] `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`,
      `npm run types:check`, `npm run check`, `npm test` and `npm run build` pass
