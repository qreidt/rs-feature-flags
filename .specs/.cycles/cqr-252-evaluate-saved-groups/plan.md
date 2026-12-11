# Plan: Evaluate rules that use saved groups

CQR-252. Planned 2026-12-11. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 5 hours. The evaluator gains four arms and a third input; the
payload, the API and Test attributes load the groups once per request.

## What changes

| Area                | Today                                  | After this cycle                                           |
|---------------------|----------------------------------------|------------------------------------------------------------|
| `Operator`          | Nine operators                         | Thirteen: `in_group`, `not_in_group`, `matches_group`, `not_matches_group` |
| `evaluate`          | `(flag, attributes)`                   | `(flag, attributes, groups)`                               |
| Payload             | `environment`, `features`              | And `saved_groups`, by key                                 |
| Payload version     | Flags, environments, live rows, rules  | And every group save or delete                             |
| Fixtures            | 65 evaluation cases                    | Group cases with a `saved_groups` input                    |

## Approach

### 1. The evaluator

`src/evaluation.rs`:

- `GroupDefinition`, an externally tagged enum, so a group serializes as
  `{"ids": [...]}` or `{"conditions": [...]}`, the design page's shape:
  - `Ids(BTreeSet<String>)`: serializes sorted, so every payload lists IDs in one
    order, and lookups are `O(log n)` over up to 10,000.
  - `Conditions(Vec<Condition>)`.
- `pub type SavedGroups = BTreeMap<String, GroupDefinition>`, sorted like `features`.
- `evaluate(flag, attributes, groups)`. `matches` reads the group named by the
  condition's first value:
  - `in_group` and `not_in_group`: the attribute's text is or isn't in an `Ids` group.
    No attribute, no group or a condition group fails both.
  - `matches_group` and `not_matches_group`: every one of a `Conditions` group's
    conditions matches, or not, checked with no groups, since a group never nests
    another. The condition's own attribute isn't read. No group or an ID group fails
    both.
- `Operator` gains the four, with `names_a_group()` and `GROUPS`, which
  `SavedGroup::uses` reads in place of CQR-251's string list. They take one value, so
  the rule form's `FitsOperator` asks for exactly one; CQR-253 checks the group.
- A saved group's own conditions refuse the four: "A group's conditions can't use
  another group."

### 2. The groups a request needs

`src/actions/flag_definitions.rs` gains `saved_groups(definitions)`: the keys that the
definitions' rules name with a group operator, loaded in one query and turned into
`GroupDefinition`s. A flag that's off has no rules in its definition, so its groups stay
out, and a scoped connection only reads its project's flags.

- `Payload` gains `saved_groups`, `#[serde(default)]` so a payload without it reads as
  none. The SDK endpoint fills it from the same definitions as `features`, inside the
  cache.
- `POST /api/evaluations` and Test attributes load the groups for their definitions and
  pass them to every `evaluate`.
- `sdk_payloads` bumps on `Created`, `Updated` and `Deleted` for `SavedGroup`. Created
  too: a rule may already name the new key.

### 3. Fixtures

- `evaluation-cases.json`: each case may carry `saved_groups`, default none. New cases
  for each operator matching and not, a missing attribute for both ID operators, a
  number attribute matching its text, an unknown group and a group of the wrong kind
  for each operator, a condition group needing all of its conditions, and
  `matches_group` ignoring the condition's attribute.
- `sdk-payload.json` gains a flag with an `in_group` and a `matches_group` rule, and the
  two groups.
- The SDK's `evaluate` learns groups in CQR-254. Until then `sdk/src/evaluate.test.ts`
  skips the cases that use groups, with a note; the client tests already compare the
  SDK with itself.

## Tests

| File                     | Test                                                                 |
|--------------------------|----------------------------------------------------------------------|
| `tests/evaluation.rs`    | Every fixture case, old and new, with its `saved_groups`             |
| `tests/sdk_payloads.rs`  | The fixture round trip with its groups                               |
| `tests/sdk_payloads.rs`  | A payload carries the groups its live rules use: not a draft's, an off flag's, another environment's or another project's, nor unused ones |
| `tests/sdk_payloads.rs`  | Editing a group's IDs bumps the version and changes the next payload's answer; creating and deleting bump too |
| `tests/sdk_payloads.rs`  | The seeded payload gains an empty `saved_groups`                     |
| `tests/api_evaluations.rs` | A group rule evaluates as the payload does, before and after an ID edit |
| `tests/evaluations.rs`   | Test attributes evaluates a group rule on the draft                  |
| `tests/saved_groups.rs`  | A group's conditions refuse the group operators                      |
| `tests/targeting_rules.rs` | A group operator takes exactly one value                           |

## Risks

- **`BTreeSet` in a fixture case.** Serde reads any array into it, so cases can list
  IDs in any order. Round-tripping `sdk-payload.json` needs its lists sorted.
- **A rule loaded as a model with a group operator.** Until now the tests wrote those as
  raw JSON. With the variants in `Operator` they load like any rule.
