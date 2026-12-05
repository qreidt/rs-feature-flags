# Plan: The environments table and the Environment model

CQR-208. Planned 2026-12-05. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small, about 1.5 hours. The same shape as CQR-203's `flags` table, with fewer
columns and a seeder.

## What changes

| Area                          | Today                          | After this cycle                                         |
|-------------------------------|--------------------------------|----------------------------------------------------------|
| Migrations                    | `users`, `cache`, `jobs`, `flags` | Plus `environments`                                   |
| Models, `src/models/`         | `User`, `Flag`                 | Plus `Environment` and `EnvironmentFactory` in `environment.rs` |
| Seeders, `database/seeders/`  | `database`, `flags`            | Plus `environments`, called by `database` before `flags` |
| Feature tests                 | 54                             | Plus `tests/environments.rs`                             |

## Approach

### 1. The migration

`laravel make:migration create_environments_table` writes the file with a UTC
timestamp. Then:

```rust
tx.schema()
    .create("environments", |table| {
        table.id();
        table.string("key").length(64).unique();
        table.text("description").nullable();
        table.timestamps();
    })
    .await
```

### 2. The model and factory

`src/models/environment.rs`, model then factory, per the `database-and-models` skill:

```rust
#[model(route_key = "key")]
pub struct Environment {
    pub id: u64,
    pub key: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Environment)]
pub struct EnvironmentFactory;

impl EnvironmentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Environment> {
        create!(Environment {
            key: fake.unique().slug(),
            description: fake.sentence(),
        })
    }
}
```

- `route_key = "key"` now, so CQR-209 and CQR-210 bind `/environments/{key}` without
  touching the model again.
- Re-export `Environment` and `EnvironmentFactory` from `src/models/mod.rs`.

### 3. The seeder

In `database/seeders/mod.rs`, beside `flags`:

```rust
#[seeder(without_events)]
pub async fn environments() -> laravel::Result<()> {
    for (key, description) in [
        ("development", "Local machines and preview builds."),
        ("staging", "Pre-release checks."),
        ("production", "Live traffic."),
    ] {
        create!(Environment::factory() { key, description }).await?;
    }

    Ok(())
}
```

- One insert per environment, in a loop, so the `id`s follow the listed order whatever
  a batch insert does (decision 4).
- `database` calls `environments().await?` before `flags().await`, so CQR-211 can turn a
  seeded flag on in `development`.

### 4. Tests

`tests/environments.rs`. Later cycles add the HTTP tests to the same file.

| Test                                   | Checks                                                   |
|----------------------------------------|----------------------------------------------------------|
| The factory makes an environment       | It saves and reads back with its key and description     |
| Keys are unique                        | A second environment with the same key fails             |
| The seeder adds three, in order        | `app.seed(seeders::environments)`, then `id` ascending gives `development`, `staging`, `production` |

## Risks

- **Seeders from tests.** `testing.md` documents `app.seed(seeders::posts)`. If the
  seeder can't be called that way, check the order with a direct call instead.

## As-built notes

Built as planned. No code deviated from the sketches above.

1. **Seeders from tests work.** `app.seed(seeders::environments)` runs the seeder in a
   test, so the risk above didn't happen and the order test calls it as planned.
2. **PostgreSQL runs in Podman.** The first test run timed out on the pool: the database
   is the `postgres` container in the Podman machine `podman-machine-default`, not
   Docker Desktop. It came back once the machine was running. `architecture.md` now
   says so beside `cargo test`.
3. **The local database had no migrations.** `laravel migrate` ran all 5, then
   `laravel db:seed environments` added the three environments. A second `db:seed`
   would fail on the unique key, so a full reseed is `laravel migrate:fresh --seed`.
