# Plan: Add the saved_groups table and SavedGroup model

CQR-250. Planned 2026-12-10. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small, about 2 hours. It copies the projects table (CQR-240) and adds two
`jsonb` columns.

## What changes

| Area      | Today        | After this cycle                                                     |
|-----------|--------------|----------------------------------------------------------------------|
| Tables    | No groups    | `saved_groups`, keyed by a unique slug                               |
| Models    | None         | `SavedGroup`, `GroupKind`, `SavedGroupFactory`, `SavedGroupPolicy`   |
| Seed data | No groups    | `beta-testers` (5 IDs on `id`) and `internal-staff` (one condition)  |

Nothing on a page changes, and no rule can name a group yet. Payloads don't change.

## Approach

### 1. The migration

`create_saved_groups_table`:

```rust
table.id();
table.string("key").length(64).unique();
table.string("name").length(100);
table.text("description").nullable();
table.string("kind").length(16);
table.string("attribute").default("id");
table.jsonb("ids").default("[]");
table.jsonb("conditions").default("[]");
table.timestamps();
```

Both lists default to `[]`, so a group of one kind is created without naming the
other kind's column.

### 2. The model

`src/models/saved_group.rs`:

- `SavedGroup` with `#[model(route_key = "key")]`: `id`, `key`, `name`,
  `description: Option<String>`, `kind: GroupKind`, `#[default] attribute: String`,
  `#[default] ids: Json<Vec<String>>`, `#[default] conditions: Json<Vec<Condition>>`
  and timestamps. `Condition` is the rules' own type from `targeting_rule.rs`.
- `GroupKind`, `Ids` or `Conditions`, stored and serialized in snake case, like
  `ValueType` and `Role`.
- `SavedGroupPolicy`: everyone reads, editors and admins write, through
  `User::can_edit`. Step 2's pages are the first to use it, but the ticket's model
  file holds it with the model, as each model here does.
- `SavedGroupFactory`: a slug key, a company name, a sentence, and by default an ID
  list of three `u_` IDs on `id`. `ids()` states that explicitly; `conditions()`
  switches to a condition group, `email` contains `@example.com`, with no IDs.

No nesting rule here: no group operator exists until CQR-252. Step 2's form refuses
them, and step 3's evaluator reads a group's conditions without groups.

### 3. The seeder

- `saved_groups`, a new seeder, `without_events` like the others: `beta-testers`,
  "Beta testers", IDs `u_1` to `u_5` on `id`, and `internal-staff`, "Internal staff",
  `email` contains `@example.com`.
- `database` runs it after `projects`, before `flags`.

### 4. Tests

`tests/saved_groups.rs`:

| Test                                          | Checks                                                     |
|-----------------------------------------------|------------------------------------------------------------|
| The factory makes an ID group                 | A slug key, kind `ids`, attribute `id`, three IDs, no conditions |
| Saved group keys are unique                   | A second `beta-testers` fails                              |
| An ID group saves and loads                   | Its IDs and attribute come back; JSON has `"kind": "ids"`  |
| A condition group saves and loads             | Its conditions come back as `Condition`s; JSON has `"kind": "conditions"` and `"ids": []` |
| The seeder adds both example groups           | `beta-testers` and `internal-staff` as the ticket says     |

## Risks

- **`#[default]` on a `Json` field.** `origin_id` and `hash_attribute` use it on plain
  columns. If the macro won't take it on `Json<Vec<_>>`, the factory and seeder name
  both lists every time.
