# Plan: Set a rollout in the rule form

CQR-222. Planned 2026-12-06. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 3 hours. The columns exist since CQR-220 and evaluation reads
them since CQR-221. This cycle lets an admin set them and shows them on the flag page.

## What changes

| Area               | Today                                             | After this cycle                                           |
|--------------------|---------------------------------------------------|------------------------------------------------------------|
| `NewTargetingRule` | Description, conditions, value                    | Plus `rollout_percentage` and `hash_attribute`             |
| `store`, `update`  | Save conditions and value                         | Also save the rollout, or clear it and reset to `id`       |
| Rule form          | Description, Conditions, Serve                    | Plus a rollout switch with Percentage and "Bucket users by" |
| Flag page          | "If …, serve X" or "Everyone gets X"              | "If …, serve X to 25% of users by `id`" or "25% of users by `id` get X" |
| Seeder             | One `country is one of BR, PT` rule in development | Plus a rule for 50% of everyone by `id`                    |

## Approach

### 1. Input and saving

`NewTargetingRule` gains two text fields:

```rust
#[validate(regex(r"\A(?:100|[1-9]?[0-9])\z").message("Enter a whole number from 0 to 100."))]
pub rollout_percentage: Option<String>,
#[validate(
    bail,
    required_with(rollout_percentage).message("Enter the attribute to bucket users by."),
    label = "attribute",
    max_length(64),
    regex(..).message(..), // the condition attribute's pattern and message
)]
pub hash_attribute: Option<String>,
```

- **Text, not `Option<i32>`.** A spike showed that `"2.5"` doesn't decode into an
  integer field. The framework then answers "The rollout percentage field must be an
  integer.", and the decoding error skips the `rules` hook, which hides the served
  value's error. As text, `2.5`, `-1` and `101` all fail one rule with the ticket's
  message, alongside every other error. `NewCondition::attribute` is an `Option` for
  the same reason.
- The pattern allows `0` to `100` with no sign, decimal point or leading zero. The
  default `TrimStrings` middleware trims first, and a blank percentage arrives as
  `None`.
- `required_with` makes the attribute required only when a percentage is sent. The
  attribute's pattern and message move into two constants shared with
  `NewCondition::attribute`, if the `validate` attribute takes a constant; otherwise
  the literal repeats.
- A JSON number such as `25` fails as "must be a string". Only the rule form sends this
  input, and it sends text, as it does for `value`.

A method on the input turns the validated text into what's saved:

```rust
impl NewTargetingRule {
    /// With no percentage the attribute goes back to `id`, so turning a rollout off leaves
    /// nothing behind.
    fn rollout(&self) -> (Option<i32>, String) { .. }
}
```

`store` saves both with `create!`, and `update` with `update!`. The percentage parses
after the pattern passed, so it can't fail there.

### 2. Seeder

`database/seeders/mod.rs` adds a second development rule to `checkout-redesign`:
position 2, no conditions, `rollout_percentage: 50`, `hash_attribute: "id"`, serving
`true`, described "Half of everyone else gets the new checkout." Users outside it get
the default, `false`. `the_seeded_rule_serves_brazil_and_not_the_us` keeps passing: it
sends no `id`, so the rollout rule skips the user.

### 3. Rule form

`targeting-rule-form.tsx` gains a fieldset between Conditions and Serve:

- A `SwitchField`: "Roll out to a percentage of users", described "Of the users who
  match, only this share gets the value. The rest move on to the next rule." It starts
  on when the rule has a percentage.
- When on, two fields side by side:
  - **Percentage:** a text input with `inputMode="numeric"`, `required`, and a `%`
    suffix in an `InputGroup`. No `min`, `max` or `type="number"`, so 101 or 2.5 reach
    the server and show its message under the field, as every other error here does.
  - **Bucket users by:** monospace, `maxLength={64}`, `required`, starting at the
    rule's attribute or `id`. Described: "Users with the same value always get the
    same result. Use `account_id` to keep accounts together."
- Both are named inputs, so `<Form>` sends them as text. When the switch is off they
  aren't rendered, and `transform` sends `rollout_percentage: null` and
  `hash_attribute: null`.
- The Serve field's "when every condition matches" stays: the rollout section above
  it says who among them gets the value.

`TargetingRule` in `resources/js/types/index.ts` gains `rollout_percentage: number |
null` and `hash_attribute: string`.

### 4. Rule sentence

`resources/js/lib/targeting-rules.ts` gains:

```ts
export function describeRollout(percentage: number, hashAttribute: string): SentencePart[] {
    return [{ text: `${percentage}% of users by `, code: false }, { text: hashAttribute, code: true }];
}
```

`RuleSentence` in `Flags/Show.tsx` reads four ways:

| Conditions | Rollout | Sentence                                              |
|------------|---------|-------------------------------------------------------|
| None       | None    | Everyone gets `true`                                  |
| None       | 50%     | 50% of users by `id` get `true`                       |
| Some       | None    | If `country` is one of `BR`, `PT`, serve `true`       |
| Some       | 25%     | If `country` is one of `BR`, `PT`, serve `true` to 25% of users by `id` |

A unit test in `targeting-rules.test.ts` covers `describeRollout` at 25% by `id`, 0%
by `id` and 100% by `company_id`.

### 5. Tests

`tests/targeting_rules.rs`:

| Test                                         | Checks                                                     |
|----------------------------------------------|------------------------------------------------------------|
| Adding a rule saves its rollout              | `"25"` by `company_id` reads back `Some(25)` and `company_id` |
| A rule may roll out to 0% or 100%            | Both ends save                                             |
| A rule without a percentage has no rollout   | No rollout fields, or `null`s, save `None` and `id`        |
| Editing a rule saves its rollout             | A rule without one gets `"50"` by `account_id`             |
| Turning the rollout off clears it            | A rule at 25% by `company_id` saved with `null`s reads back `None` and `id` |
| The percentage must be a whole number from 0 to 100 | `101`, `-1`, `2.5`, `05` and `abc` each fail with the message, and the value's error still shows |
| A percentage needs a hash attribute          | A blank attribute fails "Enter the attribute to bucket users by.", and `1st-visit` the pattern's message |
| The edit form shows the rollout              | `rule.rollout_percentage` and `rule.hash_attribute` in its props |

`the_seeder_adds_a_rule_in_development` becomes "the seeder adds two rules in
development" and checks the second rule's rollout.

### 6. Browser check

With the seeded data, in the built-in browser, light and dark:

- The flag page reads "50% of users by `id` get `true`" on development's second rule.
- The add form: turn the switch on, try 101 and a blank attribute, see both errors, then
  save 25% by `id` with a `plan is pro` condition and read the sentence.
- The edit form starts with the switch on and the values filled. Turning it off and
  saving removes the rollout from the sentence.
- Test attributes: `{"id": "u_8121"}` gets rule 2 (bucket 102), `{"id": "u_5310"}` gets
  the default (bucket 7866), and `{"country": "BR", "id": "u_5310"}` gets rule 1.

## Risks

- **`required_with` on a field whose own value fails.** The spike showed it reads
  presence, so a percentage of `abc` still requires the attribute. That's two errors
  for one mistake, which is acceptable.
- **The `%` suffix in `InputGroup`.** The group positions icons. If a text `%` sits
  badly, it moves to plain text beside a narrow input.
