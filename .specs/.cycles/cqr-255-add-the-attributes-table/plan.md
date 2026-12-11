# Plan: Add the attributes table and Attribute model

CQR-255. Planned 2026-12-11. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small, about 2 hours. It copies the saved groups table (CQR-250): one `jsonb`
list and two booleans.

## What changes

| Area      | Today          | After this cycle                                                        |
|-----------|----------------|-------------------------------------------------------------------------|
| Tables    | No schema      | `attributes`, keyed by a unique key that may hold dots                  |
| Models    | None           | `Attribute`, `DataType`, `AttributeFactory`, `AttributePolicy`          |
| Seed data | No attributes  | `id` (identifier), `email`, `country`, `plan` (enum) and `age`          |

Nothing on a page changes, evaluation doesn't read the schema, and payloads don't change.

## Approach

### 1. The migration

`create_attributes_table`:

```rust
table.id();
table.string("key").length(64).unique();
table.string("data_type").length(16);
table.jsonb("enum_values").default("[]");
table.text("description").nullable();
table.boolean("identifier").default(false);
table.boolean("archived").default(false);
table.timestamps();
```

### 2. The model

`src/models/attribute.rs`:

- `Attribute` with `#[model(route_key = "key")]`: `id`, `key`, `data_type: DataType`,
  `#[default] enum_values: Json<Vec<String>>`, `description: Option<String>`,
  `#[default] identifier: bool`, `#[default] archived: bool` and timestamps.
- `DataType`: `String`, `Number`, `Boolean` or `Enum`, stored and serialized in snake
  case, like `ValueType` and `GroupKind`.
- `AttributePolicy`: everyone reads, editors and admins write, through
  `User::can_edit`. Step 2's pages are the first to use it; the model file holds it, as
  each model here does.
- `AttributeFactory`: a slug key, a sentence, a string by default. One state per type:
  `string()`, `number()`, `boolean()` and `enumeration(values)`, which also sets the
  values. `identifier()` and `archived()` set the two flags.

### 3. The seeder

- `attributes`, a new seeder, `without_events` like the others: `id` (string,
  identifier), `email` (string), `country` (string), `plan` (enum: `free`, `pro`,
  `enterprise`) and `age` (number), each with a one-line description.
- `database` runs it after `saved_groups`, before `flags`.

### 4. Tests

`tests/attributes.rs`:

| Test                                        | Checks                                                             |
|---------------------------------------------|--------------------------------------------------------------------|
| The factory makes a string attribute        | A slug key, type `string`, no values, not an identifier, not archived |
| Attribute keys are unique                   | A second `plan` fails                                              |
| A key with a dot saves                      | `account.plan` saves and loads                                     |
| Each data type saves and loads              | All four come back, and JSON says `"data_type": "enum"` and so on  |
| An enum keeps its values in order           | `pro`, `free`, `enterprise` come back in that order                |
| The seeder adds the five example attributes | Keys, types, the `plan` values and `id` as the only identifier     |

## Risks

- **A variant named `Enum` under `#[derive(Enum)]`.** If the derive trips on it, the
  variant is spelled `Enumeration` with `#[serde(rename = "enum")]` and the column still
  stores `enum`.
