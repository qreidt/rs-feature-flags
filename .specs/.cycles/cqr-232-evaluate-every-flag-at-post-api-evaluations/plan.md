# Plan: Evaluate every flag at POST /api/evaluations

CQR-232. Planned 2026-12-06. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 4 hours. The app's first request guard and first authenticated
API route. Evaluation itself is done: `for_environment` loads the flags and `evaluate`
decides each one.

## What changes

| Area      | Today                                  | After this cycle                                                     |
|-----------|----------------------------------------|----------------------------------------------------------------------|
| Auth      | Sessions only                          | `ApiKeys`, a `RequestGuard` over bearer secrets, and `ApiKey: Authenticatable` |
| Routes    | `GET /api/sdk/{client_key}`            | Plus `POST /api/evaluations`, behind `Authenticate::via::<ApiKeys>()` |
| Handler   | None                                   | `evaluations::store` and its `EvaluateFlags` input                   |
| Key list  | The callout shows the secret           | Plus a `curl` call with the secret and `APP_URL`, with Copy. `index` gains the `app_url` prop |

## Approach

### 1. Guard and `Authenticatable`

`src/http/guards.rs`, as the stateless-auth guide writes it:

```rust
#[singleton]
pub struct ApiKeys;

impl RequestGuard for ApiKeys {
    type User = ApiKey;

    async fn user(&self, request: &Request) -> laravel::Result<Option<ApiKey>> {
        let Some(secret) = request.bearer_token() else { return Ok(None) };
        ApiKey::find_by_secret(secret).await
    }
}
```

- `bearer_token` reads only `Authorization: Bearer`, so a secret in the query string
  authenticates nothing (decision 4).
- `ApiKey` implements `Authenticatable` in `api_key.rs`: `Id = u64`, `auth_id` is the
  id, and no password and no remember token. Nothing signs a key in to a session.
- `src/http/mod.rs` gains `pub mod guards`.

### 2. Route and handler

`src/routes/api.rs`:

```rust
route.middleware(Authenticate::via::<ApiKeys>()).group(|route| {
    route.post("/evaluations", evaluations::store);
});
```

Routes in the `api` group always expect JSON: `Request::expects_json` returns `true`
for them whatever the `Accept` header. So the guard's rejection is a JSON 401 and a
validation failure a JSON 422 with no middleware of ours (decision 7). The group has
no session, so an admin's session cookie authenticates nothing there.

`src/http/handlers/evaluations.rs`:

```rust
#[laravel::input]
#[validate(anyone)]
pub struct EvaluateFlags {
    pub attributes: Option<Map<String, Value>>,
}

#[derive(Serialize)]
pub struct Evaluations {
    environment: String,
    features: BTreeMap<String, Evaluation>,
}

pub async fn store(
    Authenticated(mut key): Authenticated<ApiKey>,
    Valid(input): Valid<EvaluateFlags>,
) -> laravel::Result<Json<Evaluations>> {
    key.load(ApiKey::environment).await?;
    let attributes = input.attributes.unwrap_or_default();
    let features = flag_definitions::for_environment(&key.environment).await?
        .iter()
        .map(|(flag, definition)| (flag.clone(), evaluate(definition, &attributes)))
        .collect();
    Ok(Json(Evaluations { environment: key.environment.key.clone(), features }))
}
```

- `#[validate(anyone)]`: the guard has already authenticated the key, and
  `authenticated` would look for a session user.
- `features` stays a `BTreeMap`, so the body lists flags by key, as the payload does.
- An off flag is `{"value": null, "reason": "off"}` because `Evaluation` already
  serializes so.
- No `CacheHeaders`, unlike the SDK route. Nothing is cached, stored or logged: the
  attributes are only in the body.

### 3. The `curl` example

`resources/js/lib/evaluation-curl.ts`, after `sdk-snippet.ts`:

```ts
export function evaluationCurl(appUrl: string, secret: string): string
```

returns

```text
curl -X POST {appUrl}/api/evaluations \
  -H "Authorization: Bearer {secret}" \
  -H "Content-Type: application/json" \
  -d '{"attributes": {"id": "u_123"}}'
```

`api_keys::index` passes `app_url` from `laravel::config().app.url`, as the connection
page does, since the call is pasted elsewhere. The callout gains "Try it:" and the
command in a `pre` with Copy, under the secret.

### 4. Tests

`tests/api_evaluations.rs`:

| Test                                                | Checks                                                                 |
|-----------------------------------------------------|------------------------------------------------------------------------|
| The seeded flags answer as the ticket shows         | A `development` key, `{"id": "u_123", "country": "BR"}`: the exact body, with the seeded first rule's id, and flag keys in order in the raw text |
| Every environment answers as the flag page does     | Seeded data, a key per environment, and four users: Brazil, one inside and one outside the 50% rollout by `bucket`, and `{}`. Each environment's `checkout-redesign` equals the flag page test's flash for it |
| A rule, an off flag and the default                 | Factory flags in one environment: a matching rule gives its value and `rule_id`, an off flag `null` and `off`, no match the default and `default` |
| A user outside a rollout gets the next rule         | A 0% rule before a plain rule: the plain rule's value and id           |
| A staging key sees only staging                     | A flag with different rules in `staging` and `production`, and one on only in `production`: the staging key gets staging's value, and `off` for the other |
| A missing, wrong or deleted key is a JSON 401       | Each with `Accept: application/json` and with a raw body and no `Accept`: 401, a JSON `message`, no redirect. A secret in the query string is a 401 too |
| `attributes` must be an object                      | An array, a string and a number: a JSON 422 on `attributes`, with and without `Accept` |
| A body without `attributes` evaluates with `{}`     | `{}` and `{"attributes": null}`: the seeded rule and rollout don't match, so `checkout-redesign` is `false` by default |
| An admin session is not a key                       | Signed in through `POST /login`, the session cookie on the API call: 401 |

Plus in `tests/api_keys.rs`: the list has the `app_url` prop. And
`resources/js/lib/evaluation-curl.test.ts`: the URL and secret are filled in, and the
body is valid JSON.

### 5. Hand check

With this worktree's server on port 8010, as CQR-228's check ran it: issue a
`development` key, copy the callout's `curl` from the page, run it in a shell, and see
the seeded flags. Then the same call with a wrong secret and with no header, for the
JSON 401.

## Risks

- **`Option<Map<String, Value>>` in an input.** If `#[laravel::input]` can't decode
  into a map of JSON values, or a wrong type gives a 400 instead of a 422, take
  `Option<Value>` with a `JsonObject`-style rule, as the flag page's test does.
- **`Authenticated<ApiKey>` beside `Valid`.** The body extractor goes last. If the
  extractor wants the guard registered somewhere else, follow the error.
- **The rollout ids.** `bucket` is public in `evaluation.rs`, so the test can pick ids
  on either side of 50% instead of hard-coding them.
