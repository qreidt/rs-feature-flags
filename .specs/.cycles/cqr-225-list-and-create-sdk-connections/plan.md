# Plan: List and create SDK connections at /sdk-connections

CQR-225. Planned 2026-12-06. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 3 hours. The same shape as CQR-209's environments list and form,
plus an environment select, a copy button and a seeded connection.

## What changes

| Area      | Today                                  | After this cycle                                                     |
|-----------|----------------------------------------|----------------------------------------------------------------------|
| Routes    | `/sdk-connections` 404s                | `GET /sdk-connections`, `GET /sdk-connections/create`, `POST /sdk-connections`, behind `Authenticate` |
| Handler   | None                                   | `sdk_connections::{index, create, store}` and `NewSdkConnection`     |
| Pages     | None                                   | `SdkConnections/Index` and `SdkConnections/Create`                    |
| Component | None                                   | `copy-button.tsx`, shared with CQR-226 and CQR-233                   |
| Seeder    | No connections                         | A `sdk_connections` seeder adds "Example web app" on `development`   |

## Approach

### 1. Handler and input

`src/http/handlers/sdk_connections.rs`, after `environments.rs`:

```rust
#[laravel::input(fills = SdkConnection)]
#[validate(authenticated)]
pub struct NewSdkConnection {
    #[validate(required, max_length(64))]
    pub name: String,
    #[validate(required, exists(Environment::id), label = "environment")]
    pub environment_id: u64,
}

pub async fn index() -> laravel::Result<Page> {
    let connections = SdkConnection::query()
        .with(SdkConnection::environment)
        .order_by(SdkConnection::id.asc())
        .get()
        .await?;

    Ok(inertia::render("SdkConnections/Index", props! { connections }))
}

pub async fn create() -> laravel::Result<Page> {
    let environments = Environment::query().order_by(Environment::id.asc()).get().await?;

    Ok(inertia::render("SdkConnections/Create", props! { environments }))
}

pub async fn store(Valid(input): Valid<NewSdkConnection>) -> laravel::Result<Redirect> {
    create!(SdkConnection { ..input }).await?;

    Ok(redirect!(index))
}
```

- The input has no `client_key`: the hook from CQR-224 sets it, and a key sent with the
  form has no field to land in.
- `label = "environment"` makes the messages read "The environment field is required."
  and "The selected environment is invalid.", not `environment id`.
- Environments list in `id` order, as the environments page does.
- The three routes go in the `Authenticate` group, after the environment routes.

### 2. Seeder

A `sdk_connections` seeder in `database/seeders/mod.rs`, called by `database` after
`flags`. Like the example rule, it looks up `development` and adds the connection only
when it's there, so `laravel db:seed sdk_connections` alone adds nothing. Hooks still
run under `without_events`, which mutes only events, so the seeded connection gets a
generated key.

### 3. Pages and the copy button

`resources/js/types/index.ts` gains:

```ts
export type SdkConnection = {
    id: number;
    name: string;
    environment_id: number;
    client_key: string;
    created_at: string;
    updated_at: string;
    environment?: Environment;
};
```

`components/copy-button.tsx`: a plain Catalyst `Button` with a clipboard icon. A click
calls `navigator.clipboard.writeText(text)`, and on success the label reads "Copied"
with a check icon for two seconds. `type="button"`, so it never submits a form.

`SdkConnections/Index.tsx`, like `Environments/Index.tsx`:

- Heading "SDK connections" and a "Create connection" button.
- With no connections, `EmptyState` with the sidebar's `CodeBracketSquareIcon`: "No SDK
  connections yet", "A connection gives one app a public key to read one environment's
  flags. Create one for each app that reads them.", and the same button.
- A table: Name, Environment (the key as a zinc `Badge`, monospace), Client key
  (monospace, then the copy button), Created (`dateStyle: 'medium'`). Rows don't link
  yet: CQR-226 adds the connection page.

`SdkConnections/Create.tsx`, like `Environments/Create.tsx`:

- Name: required, `maxLength={64}`, autofocus, described "What reads these flags, so
  you know which key to delete later."
- Environment: a `Select` named `environment_id`, a placeholder "Choose an environment"
  with an empty value first, then each environment's key. Described "Can't change
  later. To point an app at another environment, create a new connection." A
  placeholder rather than the first environment, since the choice is permanent.
- Cancel back to the list, and "Create connection".

### 4. Tests

`tests/sdk_connections.rs` gains:

| Test                                             | Checks                                                              |
|--------------------------------------------------|---------------------------------------------------------------------|
| A guest is sent to sign in                       | The list, the form and the store redirect to `/login`               |
| Connections are listed oldest first              | `SdkConnections/Index`, two connections in `id` order, each with its environment's key and its client key |
| An empty list has no connections                 | `connections` is empty                                              |
| The create form lists every environment          | `SdkConnections/Create` with three environments in `id` order       |
| Creating saves and returns to the list           | A redirect to `/sdk-connections`, the name and environment saved, and a generated key |
| A key sent with the form is ignored              | Posting `client_key` saves a generated one                          |
| Bad input is rejected                            | Blank name, 65 characters, blank environment, unknown environment: each a field error, nothing saved |
| The seeder adds an example connection            | After `environments` and `sdk_connections`: "Example web app" on `development`, with a key |
| The seeder alone adds nothing                    | `sdk_connections` without environments leaves the table empty       |

### 5. Browser check

`laravel migrate:fresh --seed`, then as `test@example.com` in the built-in browser:
the sidebar's "SDK connections" opens the list with "Example web app", and stays
current on the form. Copy puts the key on the clipboard and says "Copied". A blank
form shows both field errors. Creating "iOS app" on `production` lands on the list as
the last row. Light and dark, and no console errors.

## Risks

- **A blank select into a `u64`.** If `""` fails to parse before `required` runs, the
  error may read as a type error. Then the field becomes `Option<u64>` with `required`,
  as other optional-looking inputs do.
- **The copy button inside a linked row.** Not this cycle: rows don't link until
  CQR-226.

## As-built notes

1. **A failed copy says so.** The built-in browser pane refuses clipboard writes, which
   showed that the planned button left an uncaught rejection and no feedback when the
   write fails. Browsers also refuse it outside HTTPS and `localhost`. A failed write
   now reads "Couldn't copy" with an `XMarkIcon` for two seconds, and the key stays on
   screen to select by hand. Commit `fix(CQR-225): say when a copy fails`.
