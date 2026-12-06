# Plan: List, create and delete API keys at /api-keys

CQR-228. Planned 2026-12-06. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 4 hours. The shape of CQR-225's connections list and form, with
the secret flashed once instead of a show page, and delete from the list.

## What changes

| Area      | Today                                  | After this cycle                                                     |
|-----------|----------------------------------------|----------------------------------------------------------------------|
| Routes    | `/api-keys` 404s                       | `GET /api-keys`, `GET /api-keys/create`, `POST /api-keys`, `DELETE /api-keys/{api_key}`, behind `Authenticate` |
| Handler   | None                                   | `api_keys::{index, create, store, destroy}` and `NewApiKey`          |
| Pages     | None                                   | `ApiKeys/Index`, with the issued-secret callout and a delete dialog per row, and `ApiKeys/Create` |
| Types     | No key types                           | `ApiKey`, and `issued_key` in the flash data                         |

## Approach

### 1. Handler and input

`src/http/handlers/api_keys.rs`, after `sdk_connections.rs`:

```rust
#[laravel::input]
#[validate(authenticated)]
pub struct NewApiKey {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(required, exists(Environment::id), label = "environment")]
    pub environment_id: u64,
}

/// Flashed once after a key is issued: the only time its secret leaves the server.
#[derive(Serialize)]
struct IssuedKey { name: String, secret: String }

pub async fn index() -> laravel::Result<Page> {
    let keys = ApiKey::query().with(ApiKey::environment).order_by(ApiKey::id.desc()).get().await?;
    Ok(inertia::render("ApiKeys/Index", props! { keys }))
}

pub async fn create() -> laravel::Result<Page> { /* environments by id, as for connections */ }

pub async fn store(Valid(input): Valid<NewApiKey>) -> laravel::Result<Redirect> {
    let environment = Environment::find_or_fail(input.environment_id).await?;
    let (key, secret) = ApiKey::issue(&environment, &input.name).await?;
    inertia::flash("issued_key", IssuedKey { name: key.name, secret })?;
    Ok(redirect!(index))
}

pub async fn destroy(api_key: ApiKey) -> laravel::Result<Redirect> {
    api_key.delete().await?;
    Ok(redirect!(index))
}
```

- No `fills = ApiKey`: the input doesn't become a row by itself, `issue` makes it.
- Newest first by `id`, which follows creation and never ties.
- The secret goes out as Inertia flash data, so it's in the first render of the list and
  in no later one: a reload, Back or another visit doesn't bring it back. The session
  holds it only until that render.
- `secret_hash` is `#[serde(skip)]` since CQR-227, so `keys` carries no hash. Nothing
  else on the page holds a secret.
- `{api_key}` binds by id. An unknown id is a 404.
- Routes next to the connection routes in `web.rs`, inside the `Authenticate` group.

### 2. Pages

`ApiKeys/Index.tsx`, after `SdkConnections/Index.tsx`:

- Heading "API keys" with "Create key". With no keys, `EmptyState` with the `KeyIcon`:
  "No API keys yet", "An API key lets one backend evaluate flags in one environment.
  Create one for each service that asks.", and "Create key".
- When `usePage().flash.issued_key` is set, a green callout above the table: the key's
  name, "Copy this key now. You won't see it again.", and the secret in mono with a
  `CopyButton`. It shows even when the list was empty before, since the key is in it now.
- The table: Name, Environment (a mono `Badge`), Key (`{prefix}…` in mono), Created
  (medium date), and a last column with an outline "Delete". Rows aren't links: there's
  no key page.
- Delete opens a `Dialog`, one per row as in `SdkConnections/Edit`: "Delete {name}?",
  "Backends using this key in {environment} get a 401 from their next request. This
  can't be undone." Cancel, and a red "Delete key" that sends `router.delete`.

`ApiKeys/Create.tsx`, after `SdkConnections/Create.tsx`: a back link to the list, the
heading "Create key", then the text "A backend uses it to evaluate flags in one
environment." Name (`maxLength` 100, "What uses this key, so you know which one to
delete later.") and Environment ("Can't change later. To read another environment,
create another key."). Cancel and "Create key".

`resources/js/types/index.ts` gains `ApiKey` (`id`, `name`, `environment_id`, `prefix`,
timestamps, optional `environment`) and `issued_key?: { name: string; secret: string }`
in `flashDataType`.

### 3. Tests

More in `tests/api_keys.rs`:

| Test                                             | Checks                                                                 |
|--------------------------------------------------|------------------------------------------------------------------------|
| A guest is sent to sign in                       | All four routes redirect to `/login`, and nothing is created or deleted |
| Keys are listed newest first                     | Two keys: names, environment keys, prefixes in order, no `secret_hash` and no `secret` on any key, no flash |
| An empty list has no keys                        | `keys` is empty                                                        |
| The create form lists every environment          | The seeded three in order                                              |
| Creating a key flashes its secret once           | Redirects to `/api-keys`. Followed, the flash has the name and a secret that `find_by_secret` resolves to the new key. The next `GET /api-keys` has no flash |
| Bad input is rejected                            | A blank name, 101 characters, a blank environment and an unknown environment each give their field's error. Nothing is saved |
| Deleting a key revokes it                        | Redirects to `/api-keys`, the other key stays, and `find_by_secret` finds nothing for the deleted one |
| Deleting an unknown key is a 404                 | `DELETE /api-keys/{id + 1}`                                            |

### 4. Browser check

As `test@example.com` in the built-in browser: the sidebar's "API keys" opens the
empty list, and stays current on the form. A blank form shows both field errors.
Creating "Checkout service" on `production` lands on the list with the callout. Copy
writes the secret, a reload hides the callout, and the row shows the prefix. Delete
asks, names the environment, and removes the row. At 375 px and 1280 px, light and dark,
with no console errors.

## Risks

- **A flash right after a redirect from a form.** `flags::evaluations` flashes the same
  way, so the list should get it. If a key created from an empty list doesn't show, the
  `EmptyState` branch is hiding the callout.
- **The clipboard in the built-in pane.** CQR-225's check found the pane denies it. Stub
  `navigator.clipboard` to see the written text, as that check did.

## As-built notes

1. **The callout stays until the next visit, not only until a reload.** The flash lives
   in the rendered page, so it's still on screen while a delete dialog is open. The
   delete redirects back to the list, a new visit, and the callout is gone. Nothing
   else changed from the plan.
