# Plan: Add a targeting rule

CQR-216. Planned 2026-12-05. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 4 hours. The app's first nested input, list validation and
dynamic form rows.

## What changes

| Area              | Today                                   | After this cycle                                                  |
|-------------------|-----------------------------------------|-------------------------------------------------------------------|
| Handlers          | `flags::environments::update`           | Plus `flags::environments::rules::{create, store}`                |
| Routes            | No rule routes                          | `GET .../rules/create` and `POST .../rules` under `/flags/{flag}/environments/{environment}` |
| Validation        | Flat inputs                             | `NewTargetingRule` with a `Vec<NewCondition>`, and a `FitsOperator` rule |
| `FitsValueType`   | Message says "The default value must be" | Says "The :attribute must be", so it names whichever field it checks |
| `Operator`        | Serde only                              | Also derives `Enum`, so an input field accepts only its names    |
| `evaluation`      | Private `number`                        | `pub fn number`, so validation and evaluation agree on what a number is |
| Pages             | No rule form                            | `Flags/Rules/Create`, the shared `TargetingRuleForm`, "Add rule" per environment on `Flags/Show` |
| `DefaultValueInput` | Always `default_value`                | Takes an optional `name`, `label` and `when`, so it can be the rule's serve input |

## Approach

### 1. Routes and handlers

```rust
route.get("/flags/{flag}/environments/{environment}/rules/create", flags::environments::rules::create);
route.post("/flags/{flag}/environments/{environment}/rules", flags::environments::rules::store);
```

`src/http/handlers/flags/environments/rules.rs`, declared with `pub mod rules;` in
`flags/environments.rs`, the second level of nesting.

- `create(flag, environment)` renders `Flags/Rules/Create` with `flag` and
  `environment`. Unknown keys 404 through route model binding.
- `store(flag, environment, Valid(input))`:
  1. Parses `input.value` with `flag.value_type.parse`, as `flags::update` does. The
     `rules` hook already checked it, so the `invalid!` fallback only guards a race.
  2. Finds the row with `FlagEnvironment::first_or_create`, on `flag_id` and
     `environment_id` combined with `&`, creating it with `enabled: false`. A new row is
     off, an existing one keeps its state.
  3. Takes `max(position)` of the row's rules, plus 1, or 1 when there are none.
  4. Creates the rule and redirects to `flags::show`.

### 2. The input

```rust
#[laravel::input]
#[validate(authenticated)]
pub struct NewTargetingRule {
    #[validate(max_length(255))]
    pub description: Option<String>,
    #[validate(max_items(20))]
    pub conditions: Vec<NewCondition>,
    pub value: Option<String>,
}

#[laravel::input]
pub struct NewCondition {
    #[validate(bail, required, max_length(64), regex(r"\A[A-Za-z_][A-Za-z0-9_-]*\z").message(...))]
    pub attribute: String,
    #[validate(required)]
    pub operator: Operator,
    #[validate(bail, required.message("Enter at least one value."), each(required, max_length(255)), FitsOperator)]
    pub values: Vec<String>,
}
```

- `NewTargetingRule` implements `ValidatesRequest` with a `rules` hook that adds
  `FitsValueType(Some(flag.value_type))` to `value`, as `EditFlag` does.
- `FitsOperator`, a `ValidationRule` on `values`, reads the sibling `operator` with
  `field.get("operator")`, which resolves inside the same list item. An unknown
  operator is the operator field's own error, so the rule passes it. Otherwise:
  - `in` and `not_in`: at most 100 values, "Enter at most 100 values."
  - every other operator: exactly one value, "Enter one value."
  - the four numeric operators: each value is a number by `evaluation::number`, "Enter
    a number."
- `required` on `values` rejects an empty list with "Enter at least one value."
- The framework's global `TrimStrings` and `ConvertEmptyStringsToNull` trim every
  string first, so `" BR "` is saved as `BR`.
- Two limits the ticket leaves open: a description of at most 255 characters, a short
  note like "Brazilian pro users", and each value at most 255 characters.
- `Operator` derives `Enum` as `ValueType` does, so `operator=between` fails as an
  invalid choice.

### 3. `FitsValueType`'s message

It says `"The :attribute must be {expected}."`, so `default_value` still reads "The
default value must be a number." and `value` reads "The value must be a number." The
existing flag tests pin the first.

### 4. The form

`resources/js/components/targeting-rule-form.tsx`, shared with CQR-217:

```tsx
<TargetingRuleForm flag={flag} action={url} method="post" submitLabel="Add rule" rule={optional} />
```

- Inertia's `<Form>` with a `transform` that turns each row's `values` text into a
  list: lines, trimmed, empty ones dropped, for `in` and `not_in`, and the one trimmed
  value, or none, for the rest. With no rows the browser sends no `conditions`, so the
  transform sends `[]`.
- Rows live in component state as `{ key, attribute, operator, values }`, controlled,
  so switching an operator between a text input and a textarea keeps what was typed.
  Inputs are named `conditions[${index}][attribute]` and so on, by their place, so
  removing a row re-numbers the rest.
- Each row: attribute input, operator `Select` with the words from `operatorWords`,
  value input or textarea, and a remove button. Its errors show under it: the
  attribute's, the operator's, and the first under `conditions.${index}.values`.
- "Add condition" appends an empty `equals` row, and is disabled at 20 rows.
- Description `Input`, then the serve input, `DefaultValueInput` with `name="value"`,
  `label="Serve"` and `when="when every condition matches"`, keyed by type.
- Starts with one empty row. With no rows, a line says the rule matches everyone.

`resources/js/pages/Flags/Rules/Create.tsx`: back link to the flag, "Add rule" heading,
a line naming the flag and environment, and the form posting to
`/flags/{key}/environments/{key}/rules`.

### 5. "Add rule" on the flag page

Each environment block on `Flags/Show` ends with an outline "Add rule" button linking
to the form.

### 6. Tests

In `tests/targeting_rules.rs`:

| Test                                         | Checks                                                   |
|----------------------------------------------|----------------------------------------------------------|
| The rule form shows the flag and environment | `Flags/Rules/Create` with both keys                      |
| Guests are sent to sign in                   | `GET` the form and `POST` with Inertia headers: `/login`, no rule saved |
| Unknown keys are not found                   | 404 for an unknown flag or environment, on both routes   |
| Saving a rule adds it last                   | Rules at 1 and 3, the new one at 4, conditions, value and description saved, redirect to the flag |
| Saving where there is no row creates it off  | Row created with `enabled: false`, rule at 1             |
| Saving keeps an on row on                    | An on row stays on                                       |
| A rule may have no conditions                | `conditions: []` saves                                   |
| Values are trimmed                           | `" BR "` saves as `BR`                                   |
| Every invalid field reports at once          | One request: bad attribute pattern, missing attribute, unknown operator, `in` with none, a numeric operator with text, `equals` with two, a long description and a value that doesn't fit, each under its own path, and a valid row with none |
| At most 20 conditions                        | 21 fail on `conditions`                                  |
| At most 100 values                           | 101 for `in` fail                                        |
| Numbers pass the numeric operators           | `2.5`, `-1` and `1e3` save                               |
| The serve value fits each type               | Boolean `maybe`, number `abc`, JSON `{` fail with the type's message; a string saves |

## Risks

- **`FitsOperator` on an empty list.** If a custom rule doesn't run on `[]`, the
  `required` before it covers that case anyway.
- **`<Form>` and nested names.** If `<Form>` doesn't build `conditions[0][values]` into
  an array of objects, the transform rebuilds it from the flat keys.
- **Decoding before the `rules` hook.** If an unknown operator stops decoding before
  `rules` runs, the `value` error may not show alongside it. The all-at-once test
  shows which.

## As-built notes

1. **`attribute` is an `Option<String>`.** The third risk happened, wider than
   planned. The framework skips the `rules` hook whenever any field fails to decode,
   and a blank attribute, `null` after `ConvertEmptyStringsToNull`, fails to decode
   into `String`. The served value's error then hid until the attribute was fixed. As
   an `Option` with `required`, a blank attribute is a rule error and the hook still
   runs. `From<NewCondition>` unwraps it, which validation has made safe.
2. **An unknown operator has its own test.** It still fails to decode, so it hides the
   value's error. The form's select can't send one, so the all-at-once test leaves it
   out, and `an_unknown_operator_is_rejected` covers it.
3. **The page file came early.** The page test needs `Flags/Rules/Create.tsx` to exist,
   so task 1 adds a heading-only page and task 2 adds the form.
4. **Labels.** `attribute`, `operator` and `values` carry labels, so messages read "The
   attribute field is required.", not "The conditions.1.attribute field".
5. **Condition rows aren't named inputs.** The rows are controlled state, so `transform`
   builds `conditions` from state, not from the `<Form>`'s nested names. Only
   `description` and `value` are named. With no rows, `conditions` is `[]`.
