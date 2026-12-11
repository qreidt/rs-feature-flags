# Plan: Add the projects table and Project model

CQR-240. Planned 2026-12-09. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small, about 2 hours. It copies the environments table (CQR-208) and adds one
nullable foreign key.

## What changes

| Area      | Today            | After this cycle                                                          |
|-----------|------------------|---------------------------------------------------------------------------|
| Tables    | No projects      | `projects`, keyed by a unique slug                                        |
| `flags`   | No grouping      | `project_id`, nullable, refusing a project's delete while a flag uses it  |
| Models    | `Flag` alone     | `Project` with `flags`, and `Flag::project`                               |
| Seed data | Four loose flags | `checkout`, holding `checkout-redesign`                                   |

Nothing on a page changes. The SDK payload is built from `FlagDefinition`, not from
`Flag`'s JSON, so the new column doesn't reach apps.

## Approach

### 1. The migrations

`create_projects_table`:

```rust
table.id();
table.string("key").length(64).unique();
table.string("name").length(100);
table.text("description").nullable();
table.timestamps();
```

`add_project_to_flags_table`:

```rust
table.foreign_id("project_id").nullable().constrained();
```

No `on_delete`: PostgreSQL's default refuses deleting a project a flag still points at.
No backfill: every existing flag has no project.

### 2. The models

`src/models/project.rs`:

- `Project` with `#[model(route_key = "key")]`: `id`, `key`, `name`, `description:
  Option<String>`, timestamps, and `#[has_many] flags: HasMany<Flag>`.
- `ProjectFactory`: `fake.unique().slug()` for the key, `fake.company()` for the name,
  `fake.sentence()` for the description.
- No policy yet. CQR-241 adds `ProjectPolicy` with the pages that need it.

`src/models/flag.rs`: `pub project_id: Option<u64>` and `#[belongs_to] project:
BelongsTo<Option<Project>>`, `Option` because the column is nullable, as CQR-238's
`inviter` needed.

### 3. The seeders

- `projects`, a new seeder: `create!(Project::factory() { key: "checkout", name:
  "Checkout", description: "Cart, payment and order pages." })`.
- `database` runs it before `flags`.
- `flags` looks `checkout` up first and gives `checkout-redesign` its id, or none when
  the projects seeder didn't run, the way it treats `development` today.

### 4. Tests

`tests/projects.rs`:

| Test                                         | Checks                                                       |
|----------------------------------------------|--------------------------------------------------------------|
| The factory makes a project                  | A slug key, a name, and the key as the route key             |
| Project keys are unique                      | A second `checkout` fails                                    |
| A flag may have no project                   | The factory's flag has `project_id` null                     |
| A project has flags, and a flag its project  | Both relationships load                                      |
| Unloaded relationships stay out of the JSON  | No `flags` on a project, no `project` on a flag, `project_id` present |
| A project with flags can't be deleted        | The delete fails and both rows stay; an empty project deletes |
| The seeder puts `checkout-redesign` in `checkout` | And only that flag                                      |
| The flags seeder works alone                 | `checkout-redesign` with no project                          |

## Risks

- **`constrained()` on an `alter`.** `create` tables use it today; `alter` hasn't. If it
  doesn't infer `projects`, name it with `.references("projects")`, as the invitations
  migration does.
- **A flag's JSON gains `project_id`.** A test comparing a whole flag object would
  break. None is expected; the suite says.
