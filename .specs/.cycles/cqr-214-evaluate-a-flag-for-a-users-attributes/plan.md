# Plan: Evaluate a flag for a user's attributes

CQR-214. Planned 2026-12-05. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small, about 3 hours. The app's first domain module outside models and
handlers.

## What changes

| Area          | Today                          | After this cycle                                                   |
|---------------|--------------------------------|--------------------------------------------------------------------|
| `src/`        | No evaluation                  | `src/evaluation.rs`, `pub mod evaluation;` in `src/lib.rs`         |
| Tests         | 93, all through the database   | Plus `tests/evaluation.rs`, a plain `#[test]` with no database     |
| Fixtures      | None                           | `tests/fixtures/evaluation-cases.json`                             |
| UI, routes, DB | Unchanged                     | Unchanged                                                          |

## Approach

### 1. The input: plain definitions

```rust
/// Everything evaluation needs about one flag in one environment.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FlagDefinition {
    pub enabled: bool,
    pub default_value: Value,
    pub rules: Vec<RuleDefinition>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RuleDefinition {
    pub id: u64,
    pub conditions: Vec<Condition>,
    pub value: Value,
}
```

- Plain owned values, per decision 7. Step 7 builds one per environment from the loaded
  rows, with rules already in position order. Feature 5's payload can serialize the
  same shape for the SDK.
- Not `Flag` and `Rule`: those are the model and the prelude's validation type.
- No `flag_environments` row maps to `enabled: false` at the caller, so the function
  has one off case.
- Reuses `Condition` and `Operator` from CQR-213.

### 2. The output

```rust
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Evaluation {
    pub value: Option<Value>,
    #[serde(flatten)]
    pub reason: Reason,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "reason", rename_all = "snake_case")]
pub enum Reason {
    Off,
    Rule { rule_id: u64 },
    Default,
}
```

It serializes flat: `{"value": null, "reason": "off"}`,
`{"value": true, "reason": "rule", "rule_id": 4}`, `{"value": false, "reason": "default"}`.
That is the shape the fixture expects, step 7 shows and feature 6 returns.

### 3. The function

```rust
pub fn evaluate(flag: &FlagDefinition, attributes: &Map<String, Value>) -> Evaluation
```

1. `!flag.enabled`: `Evaluation { value: None, reason: Reason::Off }`.
2. The first rule whose conditions all match (`Iterator::all`, so no conditions
   matches everyone) serves a clone of its value with `Reason::Rule`.
3. Otherwise a clone of the default value with `Reason::Default`.

A private `matches(condition, attributes)`:

- Looks up `condition.attribute` as a top-level key, dots and all.
- Turns the attribute into text: a string as is, a bool as `true` or `false`, a number
  as JavaScript prints it. `null`, arrays and objects, and a missing key, give no text,
  and the condition fails, whatever the operator.
- Single-value operators (`equals`, `not_equals`, `contains` and the four numeric ones)
  use `values[0]`, and fail when the list is empty. `in` and `not_in` use the whole list.
- The numeric operators read both sides as numbers and fail unless both are.

**Numbers as text.** A JSON number's text is its integer form when it is an integer,
`i64` or `u64`, and otherwise Rust's `f64` `Display`, which prints `10.0` as `10` and
`2.5` as `2.5`. That matches JavaScript's `String(value)`, so the SDK gets the same text
for the same JSON. `serde_json::Number`'s own `Display` would print `10.0`.

**Text as a number.** A side is a number when it is exactly a JSON number: no spaces,
no `+`, no leading `.`, no `NaN` or `Infinity`. The check is `serde_json::from_str::<f64>`
on text that has no surrounding whitespace. The SDK can use one regular expression for
the same grammar.

### 4. The fixture and its runner

`tests/fixtures/evaluation-cases.json` is a list of cases:

```json
{
    "name": "equals matches the same text",
    "flag": { "enabled": true, "default_value": false, "rules": [...] },
    "attributes": { "country": "BR" },
    "expected": { "value": true, "reason": "rule", "rule_id": 1 }
}
```

`flag` is a `FlagDefinition` as JSON. `tests/evaluation.rs` reads the file with
`include_str!`, runs every case, compares the serialized `Evaluation` with `expected`,
and fails once with the names of every case that differs. It is a plain `#[test]`, not
`#[laravel::test]`, since no database is involved.

Cases, about 45:

| Group                 | Cases                                                                    |
|-----------------------|--------------------------------------------------------------------------|
| Off and default       | Off with a matching rule, off with no rules, no rules, no rule matching  |
| Rule order            | No conditions matches everyone, first match wins, a later rule when the first fails, list order beats ids, all conditions must match |
| Each operator         | A match and a miss for each of the 9, case-sensitivity for `equals` and `contains` |
| Numbers               | Numeric text, numbers not compared as text (`1000 > 999`), non-numeric attribute, non-numeric condition value, spaces, exponent notation |
| Attribute types       | A number, a whole float, a decimal and a boolean compared as text, a boolean is not a number |
| Missing and unusable  | Missing, `null`, an array and an object, each failing a rule per operator, plus a dotted name |
| Values                | A rule serving a string, a number and a JSON object                      |

`vp check` formats JSON, so the file follows its style: 4 spaces, 120 columns.

## Risks

- **`#[serde(flatten)]` with an internally tagged enum.** Serialization supports it.
  If it doesn't compile or nests the tag, `Evaluation` gets a hand-written `Serialize`.
- **Fixture formatting.** If `vp check` rewrites the fixture, run `vp fmt` on it and
  commit the result.

## As-built notes

1. **The fixture is formatted by `vp fmt`.** The second risk happened: `vp check`
   flagged the hand-written fixture, and `vp fmt` rewrote it to 950 lines. Add cases
   by hand, then run `vp fmt tests/fixtures/evaluation-cases.json`.
2. **50 cases, not about 45.** Two more for numeric text (`+18`, `NaN` and
   `Infinity`), and one each for a dotted name that doesn't reach into an object and
   a JSON default.
