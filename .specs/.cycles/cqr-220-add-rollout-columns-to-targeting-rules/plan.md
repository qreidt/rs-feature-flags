# Plan: Add rollout columns to targeting_rules

CQR-220. Planned 2026-12-06. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small, about 1.5 hours. The table, model and factory exist since CQR-213. This
cycle adds two columns and the fields that read them.

## What changes

| Area       | Today                                          | After this cycle                                         |
|------------|------------------------------------------------|----------------------------------------------------------|
| Schema     | `targeting_rules` without a rollout            | Plus `rollout_percentage` (nullable) and `hash_attribute` (default `id`) |
| Model      | `TargetingRule` with conditions and a value    | Plus `rollout_percentage: Option<i32>` and `#[default] hash_attribute: String` |
| Factory    | One `country equals BR` rule serving `true`    | Plus a `rollout(percentage)` state                       |
| Evaluation | Unchanged                                      | Unchanged. CQR-221 reads the columns                     |

## Approach

### 1. Migration

`laravel make:migration add_rollout_to_targeting_rules_table` scaffolds an
`alter("targeting_rules", ..)` block, per `migrations.md`. Fill it with:

```rust
table.integer("rollout_percentage").nullable();
table.string("hash_attribute").default("id");
```

- Forward-only. CQR-213's `create_targeting_rules_table` is merged and stays as it is.
- The default fills `id` into every existing rule, so they behave as before: CQR-221
  reads the attribute only when a percentage is set.
- No database check on 0 to 100. The form validates it in CQR-222, as `position` and
  `value` are validated in handlers rather than in the schema.

### 2. Model and factory

`src/models/targeting_rule.rs`:

```rust
pub rollout_percentage: Option<i32>,
#[default]
pub hash_attribute: String,
```

- `Option<i32>` reads the nullable `integer`, as `position` reads into `i32`.
- `#[default]` lets `create!` omit the column and get `id` back, per `models.md`. Every
  existing `create!` of a rule keeps compiling unchanged.
- A doc comment on each field says what `null` and `0` mean.

`TargetingRuleFactory` gains:

```rust
pub fn rollout(self, percentage: i32) -> Self {
    self.state(move |rule, _| rule.rollout_percentage(percentage))
}
```

The default definition sets neither field, so a factory rule has no rollout.

### 3. Tests

`tests/targeting_rules.rs` gains:

| Test                                       | Checks                                                        |
|--------------------------------------------|---------------------------------------------------------------|
| A rule has no rollout by default           | The factory's rule reads back `None` and `"id"`               |
| The rollout state saves its percentage     | `rollout(25)` reads back `Some(25)` and `"id"`                |
| A rule saves its own hash attribute        | `create!` with `hash_attribute: "account_id"` reads it back   |
| A paused rollout keeps its zero            | `rollout(0)` reads back `Some(0)`, not `None`                 |
| A rule serializes its rollout              | `rollout_percentage` and `hash_attribute` in the JSON, `null` when unset, since `Flags/Show` will read them in CQR-222 |

## Risks

- **`#[default]` on a `String` column.** The docs show it on integers. If `create!`
  still asks for the field, the factory and the seeder pass `"id"` explicitly.
- **`T` for `Option<T>` in a factory state.** The docs list the conversion for
  `create!`. If the state's builder wants `Some(percentage)`, it gets that.
