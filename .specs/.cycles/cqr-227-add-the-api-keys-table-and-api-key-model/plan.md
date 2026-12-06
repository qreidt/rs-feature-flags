# Plan: Add the api_keys table and ApiKey model

CQR-227. Planned 2026-12-06. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small, about 2 hours. A new table and model, like CQR-224's `sdk_connections`,
with a hashed secret in place of a public key.

## What changes

| Area         | Today                                  | After this cycle                                                    |
|--------------|----------------------------------------|---------------------------------------------------------------------|
| Schema       | No API keys                            | `api_keys`: `environment_id` (cascading), `name`, `prefix`, unique `secret_hash`, timestamps |
| Model        | None                                   | `ApiKey`, `#[belongs_to] environment`, `issue` and `find_by_secret` |
| Factory      | None                                   | `ApiKeyFactory`: a company name and a throwaway secret in a new environment |
| Dependencies | No hashing crates                      | `sha2` and `hex`, as the stateless-auth guide uses                  |
| UI, routes   | Unchanged                              | Unchanged. CQR-228 issues and deletes keys, CQR-232 checks them     |

## Approach

### 1. Migration

`laravel make:migration create_api_keys_table`, filled in the style of
`create_sdk_connections_table`:

```rust
table.id();
table.foreign_id("environment_id").constrained().cascade_on_delete();
table.string("name").length(100);
table.string("prefix").length(8);
table.string("secret_hash").length(64).unique();
table.timestamps();
```

- `prefix` isn't unique: two secrets can share their first 8 characters, and only 5 of
  them are random.
- No unique `name`: a team may name two keys "Checkout service" on purpose, one per
  environment.

### 2. Model and factory

`src/models/api_key.rs`:

```rust
#[model]
pub struct ApiKey {
    pub id: u64,
    pub environment_id: u64,
    pub name: String,
    pub prefix: String,
    #[serde(skip)]
    pub secret_hash: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub environment: BelongsTo<Environment>,
}

impl ApiKey {
    pub async fn issue(environment: &Environment, name: &str) -> laravel::Result<(Self, String)> {
        let secret = format!("sk_{}", str::random(40));
        let key = create!(ApiKey { environment, name, prefix: &secret[..8], secret_hash: hash(&secret) }).await?;
        Ok((key, secret))
    }

    pub async fn find_by_secret(secret: &str) -> laravel::Result<Option<Self>> {
        ApiKey::first_where(ApiKey::secret_hash.eq(hash(secret))).await
    }
}

fn hash(secret: &str) -> String {
    hex::encode(Sha256::digest(secret))
}
```

- `issue` is the only way the app makes a key, so a plain function on the model is enough.
  No `creating` hook: unlike CQR-224's client key, the secret has to come back to the
  caller, and a hook can't return it.
- `#[serde(skip)]` is the `models.md` way to keep a column out of the JSON. Unloaded,
  `environment` stays out too.
- `find_by_secret` doesn't check the `sk_` format first. A wrong secret hashes to a
  value no row has, so the query returns `None` either way.
- `ApiKeyFactory` makes `fake.company()` in `Environment::factory()`, with the prefix
  and hash of a fresh secret that nobody keeps. Tests that need the secret call `issue`.
- No `Environment::api_keys` relationship. Nothing in feature 6 lists an environment's
  keys: CQR-228's list shows every key with its environment, from the `ApiKey` side.

### 3. Tests

`tests/api_keys.rs`:

| Test                                          | Checks                                                                 |
|-----------------------------------------------|------------------------------------------------------------------------|
| `issue` returns a secret and stores its hash  | 43 characters, `sk_` then 40 letters and digits. The row has the name, the environment, the first 8 characters and the SHA-256 hex of the secret. No column holds the secret |
| Every issued key gets its own secret          | 25 keys, 25 distinct secrets and hashes                                |
| `find_by_secret` finds the key                | The secret finds its own key among three                               |
| `find_by_secret` finds nothing for other text | Another valid-looking secret, the prefix, the hash itself, the secret with a changed letter, and `""` all return `None` |
| A deleted key no longer authenticates         | `delete` the key, then `find_by_secret` returns `None`                 |
| The factory makes a key                       | Name, environment, a `sk_` prefix and a 64-character hex hash          |
| The hash column is unique                     | `update!` to another key's hash fails                                  |
| The JSON has no secret hash                   | `serde_json::to_value` of a key has `name` and `prefix`, no `secret_hash` |
| Deleting an environment deletes its keys      | `DELETE /environments/staging` as an admin leaves only the other environment's key |

The tests use `sha2` and `hex` to compute the expected hash, which an integration test
can, since they're the package's own dependencies.

## Risks

- **`&secret[..8]` in `create!`.** The macro may want an owned value. If so, pass
  `secret[..8].to_string()`.
- **`first_where` on a skipped column.** `#[serde(skip)]` only changes serialization, so
  `ApiKey::secret_hash` should still be a column for queries. If the macro drops it,
  `models.md`'s `User::password` example shows it doesn't.
