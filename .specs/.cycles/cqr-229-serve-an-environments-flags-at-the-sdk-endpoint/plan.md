# Plan: Serve an environment's flags at GET /api/sdk/{client_key}

CQR-229. Planned 2026-12-06. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 3 hours. The app's first JSON endpoint for apps, built on the
`FlagDefinition` that `evaluate` already takes.

## What changes

| Area        | Today                                            | After this cycle                                                     |
|-------------|--------------------------------------------------|----------------------------------------------------------------------|
| Loader      | A private `definition` in `flags/evaluations.rs` | `src/actions/flag_definitions.rs`: `definition` and `for_environment` |
| Contract    | `FlagDefinition` and `RuleDefinition`            | Plus `Payload { environment, features }` in `src/evaluation.rs`      |
| API         | `GET /api/version` only                          | Plus `GET /api/sdk/{sdk_connection:client_key}`, public, cached 30 s, with an ETag |
| Page        | The connection page with the key                 | Plus an Endpoint row with the full URL and Copy                      |
| Fixture     | `evaluation-cases.json`, `bucket-cases.json`     | Plus `sdk-payload.json`                                              |

## Approach

### 1. The loader

`src/actions/mod.rs` declares `pub mod flag_definitions;`, and `src/lib.rs` declares
`pub mod actions;`. The `actions` folder is new: a home for logic shared by handlers,
as the ticket names it.

`src/actions/flag_definitions.rs`:

```rust
/// What `evaluate` needs from a flag in one environment. With no row, or an off one, the
/// flag is off there and its rules stay out.
pub fn definition(flag: &Flag, row: Option<&FlagEnvironment>) -> FlagDefinition { .. }

/// Every flag in one environment, keyed and sorted by key. Three queries, however many
/// flags: the flags, their row in this environment, and those rows' rules.
pub async fn for_environment(environment: &Environment) -> laravel::Result<BTreeMap<String, FlagDefinition>> {
    let flags = Flag::query()
        .with(
            Flag::flag_environments
                .query(|rows| rows.filter(FlagEnvironment::environment_id.eq(environment.id)))
                .with(FlagEnvironment::targeting_rules.query(|rules| {
                    rules.order_by(TargetingRule::position.asc()).order_by(TargetingRule::id.asc())
                })),
        )
        .get()
        .await?;

    Ok(flags.iter().map(|flag| (flag.key.clone(), definition(flag, flag.flag_environments.first()))).collect())
}
```

- `definition` moves unchanged except for one line: an off row contributes no rules
  (decision 4). "Test attributes" can't tell: `evaluate` returns `off` before it reads
  the rules.
- `flags/evaluations.rs` imports `definition` from the action.

### 2. The payload type and its fixture

In `src/evaluation.rs`, beside `FlagDefinition`:

```rust
/// What `GET /api/sdk/{client_key}` serves, and the SDK reads.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Payload {
    /// The environment's key.
    pub environment: String,
    /// Every flag, sorted by key.
    pub features: BTreeMap<String, FlagDefinition>,
}
```

`tests/fixtures/sdk-payload.json`, for `production`, four flags, one per value type:
`checkout-redesign` (boolean) with an `in` rule and a 25% rollout, `max-upload-mb`
(number) with the four numeric operators, `pricing-config` (json) with `contains`,
`not_in`, `equals` and `not_equals`, and `welcome-message` (string), off with no rules.
Rules without a rollout carry `"rollout": null`, since that's how `RuleDefinition`
serializes it.

### 3. The endpoint

`src/http/handlers/sdk_payloads.rs`:

```rust
pub async fn show(mut connection: SdkConnection) -> laravel::Result<Json<Payload>> {
    connection.load(SdkConnection::environment).await?;
    let environment = &connection.environment;

    Ok(Json(Payload {
        environment: environment.key.clone(),
        features: flag_definitions::for_environment(environment).await?,
    }))
}
```

`src/routes/api.rs`:

```rust
route
    .get("/sdk/{sdk_connection:client_key}", sdk_payloads::show)
    .middleware(CacheHeaders::new().public().max_age(30.seconds()).etag());
```

- API routes are stateless and set no cookies, so `public` is safe here, as
  `middleware.md` warns.
- An unknown key fails binding and gets the API's 404.

### 4. The endpoint on the connection page

`sdk_connections::show` adds `endpoint: route!(sdk_payloads::show, connection.client_key.as_str())?`,
an absolute URL from the request's scheme and host. The key goes in as text: the model
would give its `id`. `SdkConnections/Show.tsx` adds an Endpoint row after the key:
the URL in monospace, then `CopyButton`.

### 5. Tests

`tests/sdk_payloads.rs`:

| Test                                         | Checks                                                                 |
|----------------------------------------------|------------------------------------------------------------------------|
| The fixture round-trips through `Payload`    | `sdk-payload.json` deserializes and serializes back to the same JSON   |
| A key serves every flag sorted by key        | `zeta`, `alpha` and `mid` come back as `alpha`, `mid`, `zeta` in the body text, with the environment's key |
| Rules come in position order, as stored      | Three rules saved at positions 3, 1 and 2, one with a 25% rollout by `account_id`: ids, conditions, values and rollouts in position order |
| An off flag and a flag with no row have no rules | Both `enabled: false` with `rules: []`, though the off row has a rule |
| Other environments' rules never appear       | A flag on in both with a rule each: only this environment's rule      |
| An unknown key is not found                  | `GET /api/sdk/sdk-nope` is a 404                                       |
| The payload is cacheable                     | `cache-control` has `public` and `max-age=30`, an ETag is present, and sending it back as `If-None-Match` gets a 304 |
| The served payload is what `evaluate` reads  | The seeded `checkout-redesign` from the payload evaluates for `{"country": "BR"}` as the flag page's Test attributes does: rule 1, `true` |

`tests/sdk_connections.rs`: the connection page's `endpoint` prop is
`http://localhost/api/sdk/{key}` in tests.

### 6. Browser check

`curl` the seeded connection's endpoint on the dev server: the payload matches the
seeded flags, the headers are there, and `If-None-Match` gets a 304. The connection
page shows the Endpoint row with Copy, light and dark.

## Risks

- **A filtered `has_many` inside `with`.** `Flag::show` filters by ordering only. If
  `.query(..)` can't filter by `environment_id`, `for_environment` loads the rows and
  rules for the environment separately and joins them in memory, still a fixed number
  of queries.
- **`30.seconds()` needs a trait in scope.** The docs use `5.minutes()` in route files;
  if the prelude lacks it, import it from `laravel::time`.
- **The host in tests.** If the test client's host isn't `localhost`, the endpoint test
  compares against `route!` built the same way.

## As-built notes

1. **The test host is `APP_URL`'s.** Test requests arrive on `http://localhost:8000`,
   so the `endpoint` test compares against `url::to("/api/sdk/{key}")`, per the third
   risk.
2. **The API already allows any origin.** The endpoint answers with
   `access-control-allow-origin: *`, so a browser app on another origin can fetch it.
   CQR-233's client needs nothing more on the server.
3. **The URL wraps on narrow screens.** It's longer than the key, so the Endpoint row
   uses `break-all`. At 1280 px it fits on one line next to Copy.
