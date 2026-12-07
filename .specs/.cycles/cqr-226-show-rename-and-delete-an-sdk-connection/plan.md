# Plan: Show, rename and delete an SDK connection

CQR-226. Planned 2026-12-06. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 3 hours. CQR-205's show page and CQR-210's edit and delete,
for connections.

## What changes

| Area      | Today                                   | After this cycle                                                      |
|-----------|-----------------------------------------|-----------------------------------------------------------------------|
| Routes    | List, form and store                    | Plus `GET /sdk-connections/{sdk_connection}`, `GET .../edit`, `PUT` and `DELETE`, behind `Authenticate` |
| Handler   | `index`, `create`, `store`              | Plus `show`, `edit`, `update`, `destroy` and `EditSdkConnection`. `store` lands on the new page |
| Pages     | `Index`, `Create`                       | Plus `SdkConnections/Show` and `SdkConnections/Edit`. List rows link to the page |

## Approach

### 1. Handlers

In `src/http/handlers/sdk_connections.rs`:

```rust
#[laravel::input(fills = SdkConnection)]
#[validate(authenticated)]
pub struct EditSdkConnection {
    #[validate(required, max_length(64))]
    pub name: String,
}

pub async fn show(mut connection: SdkConnection) -> laravel::Result<Page> {
    connection.load(SdkConnection::environment).await?;

    Ok(inertia::render("SdkConnections/Show", props! { connection }))
}

pub async fn edit(mut connection: SdkConnection) -> laravel::Result<Page> { /* the same, "SdkConnections/Edit" */ }

pub async fn update(mut connection: SdkConnection, Valid(input): Valid<EditSdkConnection>) -> laravel::Result<Redirect> {
    update!(connection { ..input }).await?;

    Ok(redirect!(show, &connection))
}

pub async fn destroy(connection: SdkConnection) -> laravel::Result<Redirect> {
    connection.delete().await?;

    Ok(redirect!(index))
}
```

- `SdkConnection` has no `route_key`, so `{sdk_connection}` binds by `id` and anything
  else is a 404, `/sdk-connections/abc` included.
- `store` keeps the created connection and returns `redirect!(show, &connection)`.
- `EditSdkConnection` has only `name`, so the request can't reach `environment_id` or
  `client_key` (decision 6).
- Saving a rename lands on the connection's page, where the new name is the heading.
  The ticket leaves this open, and the page is where the admin came from.

### 2. Pages

`SdkConnections/Show.tsx`, after `Flags/Show.tsx`:

- A back link to SDK connections, the name as the heading, and an outline "Edit".
- A `DescriptionList`: Name, Environment (the key as a monospace badge), Client key
  (monospace, then `CopyButton`, then the public-key note of decision 3 as `Text`),
  and Created (date and time, as on the flag page).

`SdkConnections/Edit.tsx`, after `Environments/Edit.tsx`:

- Heading "Edit connection" with an outline "Delete" beside it.
- Name, editable, required, `maxLength={64}`. Environment and Client key as disabled
  fields with read-only monospace inputs, each described "Fixed when the connection was
  created."
- Cancel back to the connection's page, and "Save changes".
- The delete `Dialog`: "Delete {name}?", "Apps using this key stop getting flags. This
  can't be undone.", Cancel, and a red "Delete connection".

`SdkConnections/Index.tsx`: each row links to its page, titled with the name. The
row's link covers every cell, so `CopyButton` gets `relative` to sit above it.

### 3. Tests

`tests/sdk_connections.rs` gains, and changes the two store tests to expect the new
page:

| Test                                          | Checks                                                              |
|-----------------------------------------------|---------------------------------------------------------------------|
| A guest is sent from a connection to sign in  | Show, edit, update and delete redirect to `/login`, and nothing changes |
| The connection page shows its key             | `SdkConnections/Show` with the name, the client key and the environment's key |
| Unknown ids are not found                     | `999` and `abc` 404 on show, edit, update and delete                |
| The edit form renders                         | `SdkConnections/Edit` with the name and the environment's key        |
| Renaming keeps the key and environment        | A redirect to the page, the new name, the same key and environment  |
| The update ignores the environment and key    | `environment_id` and `client_key` posted with a name change nothing else |
| A bad name is rejected on update              | Blank and 65 characters, the old name kept                          |
| Delete removes the connection                 | A redirect to the list, the other connection kept                   |

### 4. Browser check

As `test@example.com`, on the seeded "Example web app": the list row opens its page,
and Copy in the row still copies rather than navigating. The page shows the key, Copy
and the note. Edit renames it and lands back on the page. Delete asks first, then
returns to the list. Creating a connection lands on its page. Light and dark, no
console errors.

## Risks

- **`load` on a `belongs_to`.** `Flag::show` loads a `has_many`. If `load` doesn't take
  a `belongs_to`, query with `.with(SdkConnection::environment)` by `id` instead.
- **The copy button under the row link.** Covered under approach 2; the browser check
  confirms it.
