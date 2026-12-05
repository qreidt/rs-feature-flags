# Plan: Show each environment's rules on the flag page

CQR-215. Planned 2026-12-05. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small, about 2.5 hours. The app's first nested, constrained eager load.

## What changes

| Area           | Today                                              | After this cycle                                             |
|----------------|----------------------------------------------------|--------------------------------------------------------------|
| `flags::show`  | Loads `flag.flag_environments`                     | Loads them by `id`, each with its `targeting_rules` by `position`, then `id` |
| `Flags/Show`   | Environments as one `SwitchGroup`                  | One block per environment: switch, numbered rules, "Everyone else gets" |
| Types          | `FlagEnvironment` without rules                    | `Operator`, `Condition`, `TargetingRule`, and `FlagEnvironment.targeting_rules?` |
| `resources/js/lib` | No rule helpers                                | `targeting-rules.ts` with `describeCondition` and its test  |
| Seeder         | `checkout-redesign` on in `development`            | Plus one rule there: `country` is one of `BR`, `PT`, serve `true` |
| Tests          | 94 Rust, 29 frontend                               | Plus page-props and seeder tests in `tests/targeting_rules.rs`, and 9 `describeCondition` rows |

## Approach

### 1. One eager load

```rust
flag.load(
    Flag::flag_environments
        .query(|rows| rows.order_by(FlagEnvironment::id.asc()))
        .with(FlagEnvironment::targeting_rules.query(|rules| {
            rules.order_by(TargetingRule::position.asc()).order_by(TargetingRule::id.asc())
        })),
)
.await?;
```

Two queries for the whole page, whatever the number of environments. Ordering the rows
by `id` makes the props stable for tests. The page still matches rows to environments
by `environment_id`.

### 2. Types

```ts
export type Operator = 'equals' | 'not_equals' | 'in' | 'not_in' | 'contains'
    | 'greater_than' | 'greater_than_or_equal' | 'less_than' | 'less_than_or_equal';
export type Condition = { attribute: string; operator: Operator; values: string[] };
export type TargetingRule = {
    id: number; flag_environment_id: number; position: number; description: string | null;
    conditions: Condition[]; value: unknown; created_at: string; updated_at: string;
};
```

`FlagEnvironment` gains `targeting_rules?: TargetingRule[]`, present when loaded.

### 3. `describeCondition`

`resources/js/lib/targeting-rules.ts`:

```ts
export type SentencePart = { text: string; code: boolean };
export function describeCondition(condition: Condition): SentencePart[]
```

It returns parts, not a string, so the page can set the admin's own words, the
attribute and each value, in Catalyst's `Code`. The words per operator:

| Operator                | Words           |
|-------------------------|-----------------|
| `equals`                | is              |
| `not_equals`            | is not          |
| `in`                    | is one of       |
| `not_in`                | is none of      |
| `contains`              | contains        |
| `greater_than`          | is greater than |
| `greater_than_or_equal` | is at least     |
| `less_than`             | is less than    |
| `less_than_or_equal`    | is at most      |

Values are joined with ", ". The test table has a row per operator and writes the
expected sentence with backticks around code parts, as the ticket does:
`` `country` is one of `BR`, `PT` ``.

### 4. The blocks

`Flags/Show.tsx` replaces the single `SwitchGroup` with one block per environment,
divided by a border:

- The `SwitchField` as today: key, description, switch.
- Off: a line, "Off. Apps get no value here, whatever the rules say.", and the rules
  below it at half opacity.
- Rules: an ordered list. Each reads "If `a` … and `b` …, serve `value`", with its
  description under it in muted text. A rule with no conditions reads "Everyone gets
  `value`".
- After the rules: "Everyone else gets `default`". With no rules: "No rules. Everyone
  gets the default value."
- Values show as `JSON.stringify(value)` in `Code`, like the default value at the top.

The page finds each environment's row with `environment_id`, and takes `enabled` and
`targeting_rules` from it. A missing row is off with no rules.

### 5. Seeder

The `flags` seeder keeps the `development` row it creates and adds one rule to it:
position 1, `country` in `BR`, `PT`, serving `true`, with the description "Launch
markets get the new checkout first."

### 6. Tests

`tests/targeting_rules.rs`:

| Test                                        | Checks                                                   |
|---------------------------------------------|----------------------------------------------------------|
| The flag page sends each row's rules in order | Two rows, rules at positions 2, 1 and 1: each row's rules in position order, with conditions and value |
| An off row still sends its rules            | `enabled: false` with one rule: the rule is in the props |
| The seeder adds a rule in development       | After `seeders::database`: one rule, on `checkout-redesign`'s `development` row, `country in BR, PT`, `true` |
| The flags seeder alone adds no rules        | After `seeders::flags`: `targeting_rules` is empty       |

## Risks

- **`query(..).with(..)` on a has-many inside `load`.** The docs show it on a query.
  If `load` rejects it, use `Flag::query().with(..)` on the flag's id.
- **Long JSON values.** A JSON rule value in one line of `Code` can be wide. It wraps
  with `break-all`. A larger layout waits for a JSON flag with rules.

## As-built notes

1. **The intro line says more.** Besides off meaning no value, it now says that where
   the flag is on, rules run in order and the first match serves its value.
2. **Neither risk happened.** `query(..).with(..)` works inside `load`, and the seeded
   rule's value is short. Long JSON values still wait for a JSON flag with rules.
