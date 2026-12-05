# Plan: Add the targeting_rules table and TargetingRule model

CQR-213. Planned 2026-12-05. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small, about 2 hours. The app's first `jsonb` column with a typed Rust shape.

## What changes

| Area           | Today                                             | After this cycle                                             |
|----------------|---------------------------------------------------|--------------------------------------------------------------|
| Migrations     | `users`, `cache`, `jobs`, `flags`, `environments`, `flag_environments` | Plus `targeting_rules`                     |
| Models         | `User`, `Flag`, `Environment`, `FlagEnvironment`  | Plus `TargetingRule`, `Condition`, `Operator` and `TargetingRuleFactory`. `FlagEnvironment` gets `#[has_many] targeting_rules` |
| Feature tests  | 86                                                | Plus `tests/targeting_rules.rs`                               |
| UI, routes     | Unchanged                                         | Unchanged                                                    |

## Approach

### 1. The migration

`laravel make:migration create_targeting_rules_table`, then:

```rust
tx.schema()
    .create("targeting_rules", |table| {
        table.id();
        table.foreign_id("flag_environment_id").constrained().cascade_on_delete();
        table.integer("position");
        table.text("description").nullable();
        table.jsonb("conditions");
        table.jsonb("value");
        table.timestamps();
        table.index(["flag_environment_id", "position"]);
    })
    .await
```

No unique index on the pair: CQR-218 swaps two positions, and a unique index would
make the swap need a third, temporary value.

### 2. The model

`src/models/targeting_rule.rs`, top-down as the skill asks: model, its types, factory.

```rust
#[model]
pub struct TargetingRule {
    pub id: u64,
    pub flag_environment_id: u64,
    pub position: i32,
    pub description: Option<String>,
    pub conditions: Json<Vec<Condition>>,
    pub value: Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub flag_environment: BelongsTo<FlagEnvironment>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Condition {
    pub attribute: String,
    pub operator: Operator,
    pub values: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Operator { Equals, NotEquals, In, NotIn, Contains, GreaterThan, GreaterThanOrEqual, LessThan, LessThanOrEqual }
```

- `conditions` is `db::Json<Vec<Condition>>`, which `models.md` lists for a list in a
  JSON column. It serializes as the bare list, so Inertia pages get
  `conditions: [{ attribute, operator, values }]`.
- `Operator` lives in JSON, not in its own column, so it needs serde only, not
  `#[derive(Enum)]`. Its snake_case names are the ones in the ticket.
- `value` is `serde_json::Value`, like `Flag::default_value`.
- `position` is `i32` for the `integer` column.
- `FlagEnvironment` gets `#[has_many] pub targeting_rules: HasMany<TargetingRule>`.
  Unloaded, it stays out of the JSON, so today's pages don't change.

### 3. The factory

```rust
create!(TargetingRule {
    flag_environment: FlagEnvironment::factory(),
    position: 1,
    description: fake.sentence(),
    conditions,   // Json(vec![country equals BR])
    value: json!(true),
})
```

Tests that need several rules on one row use `for_(TargetingRule::flag_environment,
&row)` and set `position` themselves.

### 4. Tests

`tests/targeting_rules.rs`:

| Test                                           | Checks                                                   |
|------------------------------------------------|----------------------------------------------------------|
| The factory makes a rule                       | Saved with a row, `country equals BR`, value `true`      |
| Conditions come back unchanged                 | One condition per operator, several values for `in`, equal after a reload |
| A rule serializes for the pages                | `conditions` is a list of objects with snake_case operators |
| Rules load in position order                   | Positions 3, 1, 2 on one row load as 1, 2, 3, and another row's rule stays out |
| Deleting a flag removes its rules              | `DELETE /flags/{key}` leaves only the other flag's rule  |
| Deleting an environment removes its rules      | `DELETE /environments/{key}` leaves only the other environment's rule |
| Deleting the row removes its rules             | `row.delete()` leaves none of its rules                  |

## Risks

- **`Json<Vec<T>>` inside `create!`.** The docs ask for a variable or parentheses
  around inline struct literals. The factory and tests bind `conditions` to a variable
  first.
- **`integer` and `i32`.** If the schema builder's `integer` maps to a different width
  on PostgreSQL, the model's type follows it.

## As-built notes

None yet.
