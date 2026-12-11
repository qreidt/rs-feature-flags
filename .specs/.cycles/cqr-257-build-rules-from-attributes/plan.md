# Plan: Build rules from the attribute schema

CQR-257. Planned 2026-12-11. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** large, about 6 hours. Server checks on three inputs, the condition editor
learning types, two forms' attribute fields becoming selects, and a note on the flag
page.

## What changes

| Area                  | Today                                      | After this cycle                                                                 |
|-----------------------|--------------------------------------------|----------------------------------------------------------------------------------|
| Attribute names       | Letters, digits, `_` and `-`               | Dots too, as declared keys allow                                                 |
| Operator table        | None: any operator on any attribute        | `DataType::operators` and `Attribute::allows` in Rust, `operatorsFor` in TypeScript |
| Rule and group checks | Values fit the operator                    | With a schema: the attribute is in it, the operator fits its type, the values fit too, and the hash and ID group attributes are identifiers |
| Rule and group forms  | Free-text attribute, every operator, text values | With a schema: selects of declared attributes, their operators, and typed value fields |
| Flag page             | Rules as sentences                         | A note under a rule naming an attribute outside the schema                       |

The schema is the unarchived attributes. While it's empty, every form and check works
as in v1, so a fresh install and the existing tests that declare nothing keep working.
Evaluation doesn't change.

## Approach

### 1. The operator table in Rust

In `src/models/attribute.rs`:

- `DataType::operators(self) -> &'static [Operator]`, the ticket's table, in the form's
  order. `DataType::words(self)`: "a string", "a number", "a boolean", "an enum", for
  messages.
- `Attribute::schema()`: the unarchived attributes, by key.
- `Attribute::allows(&self, operator)`: a value operator when its type's list has it;
  `in_group` and `not_in_group` when it's an identifier; the condition group operators
  always, since they don't read it.
- `Attribute::value_error(&self, value) -> Option<String>`: a number that
  `evaluation::number` can't read is "Enter a number."; a boolean other than `true` or
  `false` is "Choose true or false."; an enum value outside its list is "gold isn't one
  of plan's values."; a string is always fine.

### 2. The server checks

In `src/http/handlers/flags/environments/rules.rs`, as custom rules beside
`FitsOperator`, each loading `Attribute::schema()` and passing while it's empty:

- `InSchema` on `NewCondition.attribute`, last after the regex: when the operator reads
  an attribute, a key outside the schema is "plan_tier isn't in the attribute schema."
  An archived attribute isn't in the schema, so it gets the same message.
- `OperatorFits` on `NewCondition.operator`: with a declared attribute, an operator it
  doesn't allow is "Choose an operator that fits a number.", or for the ID group pair
  on a non-identifier, "Only an identifier attribute can be in an ID group."
- `ValuesFit` on `NewCondition.values`, after `FitsOperator`: with a declared attribute
  and an operator it allows, the first value with a `value_error` is the error. Group
  operators are skipped: their value is a group key.
- `IsIdentifier` on `NewTargetingRule.hash_attribute` and both saved group inputs'
  `attribute`: a key outside the schema gets `InSchema`'s message, and a declared
  attribute that isn't an identifier is "Choose an identifier attribute." On the group
  inputs it passes when a `kind` beside it isn't `ids`.

`NewCondition` serves the saved group inputs too, so a condition group's conditions get
the same checks with no change to `saved_groups.rs` beyond its attribute.

The four attribute regexes, the condition's, the hash attribute's and both group
inputs', become `\A[A-Za-z_][A-Za-z0-9_.-]*\z`: "The attribute may only use letters,
digits, dashes, underscores and dots, and must start with a letter or underscore."

### 3. Props

`attributes`, from `Attribute::schema()`, joins the props of `rules::create` and
`edit`, `saved_groups::create` and `edit`, and `flags::show`. CQR-258 reuses the flag
page's for Test attributes.

### 4. The forms

- `resources/js/lib/attribute-operators.ts`: `typeOperators`, the table by type, and
  `operatorsFor(attribute)`, its type's operators then `in_group` and `not_in_group`
  for an identifier. A Vitest table per type and for an identifier.
- `ConditionEditor` takes `attributes`. With some, each row:
  - Attribute: a select reading "plan · enum", starting at "Choose an attribute", with
    the attribute's description under it. A key outside the schema, from an existing
    rule, stays as one more option, "plan_tier · not in the schema", so the row reads
    as saved and the server names the problem.
  - Operator: the attribute's operators, and in the Saved groups group the ID pair for
    an identifier and the condition pair always. With no attribute picked, or one
    outside the schema, every operator, as in v1. The current operator stays listed if
    it doesn't fit.
  - Value: a true or false select for a boolean; for an enum, a select of its values,
    or a checkbox per value for `in` and `not_in`; for a number, a decimal input; a
    string as in v1.
  - Picking another attribute keeps the operator if it fits, else `equals`, and keeps
    the values only between two strings or two numbers.
- `TargetingRuleForm` takes `attributes` and passes them on. With some, "Bucket users
  by" is a select of the identifiers, starting at the rule's own, else `id`, else the
  first. With none marked, it says to mark one under Attributes, linked.
- `SavedGroupForm` does the same for an ID group's attribute and passes `attributes` to
  its condition editor.
- `Flags/Rules/Create` and `Edit`, `SavedGroups/Create` and `Edit` pass the prop.

### 5. The flag page

`strayAttributes(rule, schema)` in `resources/js/lib/attributes.ts`: with a schema, the
keys of the rule's conditions that read an attribute, then its hash attribute when it
has a rollout, that the schema lacks, each once. A Vitest table. `Flags/Show` takes
`attributes` and puts a line under each such rule's sentence, with a warning icon:
"`plan_tier` isn't in the attribute schema." The rule keeps working.

### 6. Tests

`tests/targeting_rules.rs`, with a `schema()` helper declaring `id` (identifier),
`country`, `age`, `verified`, `plan` (free, pro, enterprise) and an archived
`plan_tier`:

| Test                                          | Checks                                                              |
|-----------------------------------------------|---------------------------------------------------------------------|
| Without a schema any attribute saves          | Only archived attributes: `plan_tier` and dotted names save         |
| A schema limits the attributes                | Undeclared and archived are errors; declared saves; `matches_group` needs none |
| Operators must fit the type                   | `contains` on a number, `greater_than` on a boolean or enum, `in_group` on a non-identifier; `in_group` on `id` saves |
| Values must fit the type                      | A word for a number, `yes` for a boolean, `gold` among an enum's values |
| The hash attribute must be an identifier      | Undeclared and non-identifier are errors; `id` saves                |
| The rule forms send the schema                | `attributes` on both forms, unarchived, by key                       |

The hash attribute regex test takes the new message. `tests/saved_groups.rs`: an ID
group's attribute must be an identifier, a condition group's conditions follow the
schema on store and update, and both forms send the schema. `tests/flags.rs`: the flag
page sends it. `tests/attributes.rs`: `allows` and `value_error` per type.

Vitest: `operatorsFor` and `strayAttributes`.

## Risks

- **Three queries a condition.** Each rule loads the schema, so a rule with 20
  conditions reads it about 60 times. It's an admin form and a small table; if it's
  slow, the rules share one load through a request extension.
- **A rule on an enum-typed field.** `OperatorFits` sits on `operator: Operator`. If
  custom rules don't run on enum fields, it moves to `values` with the operator's path
  in the message.
- **Seeded tests.** `seeders::database` now declares five attributes, so a test that
  seeds and then posts a rule on another name gets an error; such a test declares what
  it uses.

## Out of scope

- Test attributes on the flag page: CQR-258.
- The review and history pages' sentences don't get the note.
- Evaluation, the payload and the SDK: unchanged.
