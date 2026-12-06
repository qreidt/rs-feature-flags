# Plan: Change a rollout's percentage from the flag page

CQR-223. Planned 2026-12-06. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small, about 2 hours. CQR-218's `rules::position` is the pattern for the
sub-resource, and CQR-222 settled how the percentage validates.

## What changes

| Area        | Today                                         | After this cycle                                          |
|-------------|-----------------------------------------------|-----------------------------------------------------------|
| Routes      | Rules have `position` as a sub-resource       | Plus `PUT .../rules/{targeting_rule}/rollout`             |
| Handler     | None                                          | `rules::rollout::update` with a `NewRollout` input        |
| Flag page   | A rollout rule reads its percentage           | Plus a percentage input and Save under each rollout rule  |

## Approach

### 1. The handler

`src/http/handlers/flags/environments/rules/rollout.rs`, declared with
`pub mod rollout;` beside `pub mod position;`:

```rust
#[laravel::input]
#[validate(authenticated)]
pub struct NewRollout {
    #[validate(
        bail,
        required.message("Enter a whole number from 0 to 100."),
        regex(r"\A(?:100|[1-9]?[0-9])\z").message("Enter a whole number from 0 to 100."),
    )]
    pub rollout_percentage: Option<String>,
}

/// Changes only the percentage, so the release loop of 5%, 25% and 100% never opens the
/// rule form.
pub async fn update(
    flag: Flag,
    environment: Environment,
    mut rule: TargetingRule,
    Valid(input): Valid<NewRollout>,
) -> laravel::Result<Redirect> { .. }
```

- Text and the same pattern as `NewTargetingRule::rollout_percentage`, so `2.5` gets
  the same message. `required` uses it too: a blank input is the same mistake.
- `#[validate(authenticated)]`, as `MoveRule` has. The route sits in the
  `Authenticate` group as well.
- Order, as in `position::update`: validation, then `ensure_rule_of`, then
  `abort_if(rule.rollout_percentage.is_none(), 404)`, since a rule without a rollout
  has no percentage to change.
- `update!(rule { rollout_percentage: Some(percentage) })` touches one column. The
  text parses after the pattern passed; an `invalid!` guards the parse rather than
  saving `None`, which would turn the rollout off.
- Redirects to the flag page.

`src/routes/web.rs` adds the route after `position`'s:
`route.put("/flags/{flag}/environments/{environment}/rules/{targeting_rule}/rollout",
flags::environments::rules::rollout::update)`.

### 2. The inline control

`Flags/Show.tsx` gains a `RolloutControl`, shown under a rule's sentence and
description when `rule.rollout_percentage !== null`:

- An Inertia `<Form>` with `method="put"`, the rule's `/rollout` URL and
  `options={{ preserveScroll: true, preserveState: true }}`, as Test attributes uses.
  A `<Form>` keeps its own errors, so an error shows only under the rule that was saved.
- A narrow text input named `rollout_percentage`, `inputMode="numeric"`, starting at
  the rule's percentage, with a `%` suffix in an `InputGroup`, as in the rule form, and
  `aria-label` "Percentage for rule N". Text rather than `type="number"`, as in the rule
  form, so 101 or 2.5 reach the server and its message shows under the input.
- An outline "Save" button, disabled while saving, with `aria-label` "Save rule N's
  percentage".
- `preserveState` keeps the typed text through the redirect: after a save it's the
  saved number, and after an error it stays for the fix.

### 3. Tests

`tests/targeting_rules.rs`:

| Test                                              | Checks                                                   |
|---------------------------------------------------|----------------------------------------------------------|
| Saving a percentage changes only the percentage   | A 25% rule by `company_id`, with a condition, a description and position 2, saved at 50: only the percentage changes |
| Widening keeps everyone in                        | Ids `u_1` to `u_1000` through `evaluate`, built from the rule before and after a save from 25 to 50: everyone served at 25 is served at 50, and 50 serves more |
| The percentage must be a whole number from 0 to 100 | `101`, `-1`, `2.5` and blank each fail with the message, and the rule stays at 25 |
| Another flag's or environment's rule is not found | As the move test: a staging rule, another flag's rule and a missing id, all with rollouts, 404 and stay at 25 |
| A rule without a rollout is not found             | A valid body on a factory rule 404s, and the rule keeps no rollout |
| A guest can't change a percentage                 | Redirected to sign in, the rule unchanged                 |

The widening test builds `FlagDefinition` and `RuleDefinition` from the saved rule's
columns, as `definition` does, so it checks what the database holds.

### 4. Browser check

On the seeded database, light and dark: development's 50% rule shows the control and
the `country` rule doesn't. Save 101 and see the error under that rule only, then save
25 and read "25% of users by `id` get `true`", with the scroll kept. Test attributes:
`u_2077`, bucket 2822, is outside 25% and gets the default, and after saving 50 it gets
the rule.

## Risks

- **Errors on a page of many forms.** If `<Form>` shared page-level errors, every
  rollout input would show the message. Inertia's form helper keeps errors per
  instance; the browser check confirms it with two rollout rules.
