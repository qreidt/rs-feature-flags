# Plan: The flags table and the Flag model

CQR-203. Planned 2026-12-05. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small, about 2 hours. The repo's second model and first enum and JSON
columns.

## What changes

| Area                         | Today                         | After this cycle                                              |
|------------------------------|-------------------------------|---------------------------------------------------------------|
| Migrations                   | `users`, `cache`, `jobs`      | Plus `flags`                                                  |
| Models, `src/models/`        | `User`                        | Plus `Flag`, `ValueType` and `FlagFactory` in `flag.rs`       |
| Feature tests                | 26                            | Plus `tests/flags.rs`                                         |

## Approach

### 1. The migration

`laravel make:migration create_flags_table` writes the file with a UTC timestamp.
Then:

```rust
tx.schema()
    .create("flags", |table| {
        table.id();
        table.string("key").length(64).unique();
        table.string("value_type").length(16);
        table.text("description").nullable();
        table.jsonb("default_value");
        table.timestamps();
    })
    .await
```

- `key` gets a unique index, the lookup every later page uses (CQR-205 puts it in the
  URL).
- `value_type` is a plain string column. `ValueType` derives `Enum`, which stores each
  variant's Serde name, so the column holds `boolean`, `string`, `number` or `json`.
- `default_value` is `jsonb`, read as `serde_json::Value`.

### 2. The model

`src/models/flag.rs`, ordered model, then enum, then factory, per the
`database-and-models` skill:

```rust
#[model]
pub struct Flag {
    pub id: u64,
    pub key: String,
    pub value_type: ValueType,
    pub description: Option<String>,
    pub default_value: serde_json::Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ValueType {
    Boolean,
    String,
    Number,
    Json,
}
```

Re-export `Flag`, `FlagFactory` and `ValueType` from `src/models/mod.rs`.

### 3. `ValueType::parse`

```rust
impl ValueType {
    pub fn parse(self, input: &str) -> Option<serde_json::Value> {
        match self {
            Self::Boolean => match input {
                "true" => Some(Value::Bool(true)),
                "false" => Some(Value::Bool(false)),
                _ => None,
            },
            Self::String => Some(Value::String(input.to_owned())),
            Self::Number => serde_json::from_str::<Number>(input.trim()).ok().map(Value::Number),
            Self::Json => serde_json::from_str(input).ok(),
        }
    }
}
```

- Number goes through `serde_json::Number`, so `"3"` stays an integer, `"1.5"` is a
  float, and `"abc"`, `"NaN"` and `"1e400"` fail.
- Booleans accept only the two words a form switch sends. `"1"`, `"yes"` and `"True"`
  fail.
- String accepts anything, the empty string included.

### 4. The factory

`FlagFactory::definition` makes a boolean flag defaulting to `false`, with
`fake.unique().slug()` as the key, since slugs are lowercase words and hyphens. States
`string()`, `number()` and `json()` set the type and a matching default value.

### 5. Tests

`tests/flags.rs`. Later cycles add the HTTP tests to the same file.

| Test                                | Checks                                                        |
|-------------------------------------|---------------------------------------------------------------|
| The factory makes each type         | One flag per state saves and reads back with its type and value |
| Keys are unique                     | Creating a second flag with the same key fails                |
| `ValueType::parse` table            | The rows from the acceptance criteria, plus integers, floats, `"NaN"`, `"True"` and the empty string |

## Risks

- **Enum and `jsonb` columns are new to the repo.** The sketches follow `models.md`.
  The compiler has the last word.
- **`fake.unique().slug()` length.** Slugs of several words could pass 64 characters.
  If the factory trips the column length, use fewer words.

## As-built notes

Recorded 2026-12-05.

1. **Factories with states use `create()`.** `create!(..)` takes a factory only when
   column overrides follow it, as in `create!(Flag::factory() { key: "a" })`. A factory
   with a state is created with `Flag::factory().string().create()`.
2. **The parse table is a plain `#[test]`.** `ValueType::parse` needs no application,
   so its 19 rows run without `#[laravel::test]`.
3. **Everything else is as planned.** The migration, the model, the enum and `parse`
   compiled as sketched, and `fake.unique().slug()` stayed within 64 characters.
