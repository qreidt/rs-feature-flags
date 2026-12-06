# Plan: Add the sdk_connections table and SdkConnection model

CQR-224. Planned 2026-12-06. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small, about 2 hours. A new table and model, like CQR-208's environments, plus
the app's first model hook.

## What changes

| Area         | Today                                  | After this cycle                                                    |
|--------------|----------------------------------------|---------------------------------------------------------------------|
| Schema       | No connections                         | `sdk_connections`: `name`, `environment_id` (cascading), unique `client_key`, timestamps |
| Model        | None                                   | `SdkConnection`, `#[belongs_to] environment`, a `creating` hook that sets the key |
| Factory      | None                                   | `SdkConnectionFactory`: a company name in a new environment          |
| Environment  | No relationships                       | `#[has_many] sdk_connections`                                       |
| UI, routes   | Unchanged                              | Unchanged. CQR-225 lists and creates connections                    |

## Approach

### 1. Migration

`laravel make:migration create_sdk_connections_table`, filled in the style of
`create_flag_environments_table`:

```rust
table.id();
table.string("name").length(64);
table.foreign_id("environment_id").constrained().cascade_on_delete();
table.string("client_key").unique();
table.timestamps();
```

- `length(64)` matches the form's limit, as `environments.key` does.
- No unique index on `name`: two apps may share a name (decision 6).

### 2. Model, hook and factory

`src/models/sdk_connection.rs`:

```rust
#[model(hooks)]
pub struct SdkConnection {
    pub id: u64,
    pub name: String,
    pub environment_id: u64,
    pub client_key: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub environment: BelongsTo<Environment>,
}

impl Hooks for SdkConnection {
    async fn creating(connection: &mut Draft<Self>) -> laravel::Result<()> {
        connection.set(SdkConnection::client_key, format!("sdk-{}", str::random(16)));
        Ok(())
    }
}
```

- The hook always sets the key, even when a caller passes one, so every key in the
  table comes from the generator. No `updating` hook: nothing edits the key, and
  CQR-226's edit form takes only the name.
- `models.md` says a required column supplied by a hook is checked at runtime, so
  `create!` without `client_key` should compile. If it doesn't, the factory ends with
  `..` to opt out of the compile-time check.
- `SdkConnectionFactory` makes `fake.company()` in `Environment::factory()`.

`Environment` gains `#[has_many] pub sdk_connections: HasMany<SdkConnection>`.
Unloaded, it stays out of the JSON, as `Flag::flag_environments` does, so the
environment pages don't change.

### 3. Tests

`tests/sdk_connections.rs`:

| Test                                         | Checks                                                                 |
|----------------------------------------------|------------------------------------------------------------------------|
| The factory makes a connection               | Name and environment read back, and the key has the `sdk-` format      |
| `create!` alone gets a key                   | A plain `create!` with a name and an environment gets a key in the format |
| A given key is replaced                      | `create!` with `client_key: "sdk-mine"` saves a generated key instead  |
| Every connection gets its own key            | 25 factory connections, 25 distinct keys                               |
| The key column is unique                     | `update!` to another connection's key fails                            |
| An environment loads its connections         | Two in `production` and one elsewhere: `production.sdk_connections()` returns the two |
| Deleting an environment deletes its connections | `DELETE /environments/staging` as an admin leaves only the other environment's connection |

The format check is a small helper, `sdk-` plus 16 ASCII letters and digits, rather
than a new `regex` dependency.

## Risks

- **`Draft::set` with a `String`.** The docs set a slug, so a `String` should do. If
  the column wants a reference, pass `&key`.
- **The compile-time required check.** Covered under approach 2.
