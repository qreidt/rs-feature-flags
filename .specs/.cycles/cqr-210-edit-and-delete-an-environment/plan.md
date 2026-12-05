# Plan: Edit and delete an environment

CQR-210. Planned 2026-12-05. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small, about 2 hours. CQR-207's edit and delete for flags, with one editable
field and the delete button on the form instead of a show page.

## What changes

| Area                          | Today                                   | After this cycle                                   |
|-------------------------------|-----------------------------------------|----------------------------------------------------|
| `environments` handlers       | `index`, `create`, `store`              | Plus `edit`, `update`, `destroy`                   |
| Routes                        | `GET` and `POST /environments`, `GET /environments/create` | Plus `GET /environments/{environment}/edit`, `PUT` and `DELETE /environments/{environment}` |
| Pages                         | `Environments/Index`, `Environments/Create` | Plus `Environments/Edit`. List rows link to it |
| Feature tests                 | 64                                      | Plus the edit and delete tests in `tests/environments.rs` |

## Approach

### 1. The handlers

In `src/http/handlers/environments.rs`:

```rust
/// The key is fixed once an environment exists, so this input has no field that could write it.
#[laravel::input(fills = Environment)]
#[validate(authenticated)]
pub struct EditEnvironment {
    #[validate(max_length(1000))]
    pub description: Option<String>,
}

pub async fn edit(environment: Environment) -> Page {
    inertia::render("Environments/Edit", props! { environment })
}

pub async fn update(mut environment: Environment, Valid(input): Valid<EditEnvironment>) -> laravel::Result<Redirect> {
    update!(environment { ..input }).await?;

    Ok(redirect!(index))
}

pub async fn destroy(environment: Environment) -> laravel::Result<Redirect> {
    environment.delete().await?;

    Ok(redirect!(index))
}
```

- `Environment` binds by key through CQR-208's `route_key`, so an unknown key is a 404
  before validation runs.
- `EditFlag` needed a `ValidatesRequest` impl to load the flag for its rules.
  `EditEnvironment` has no cross-field rule, so `#[validate(authenticated)]` is enough.
- No `flag_environments` table exists yet. CQR-211 adds it with
  `cascade_on_delete()`, and its tests check that deleting an environment removes its
  rows (decision 2).

### 2. The routes

After `/environments/create`, so `create` keeps winning over `{environment}`:

```rust
route.get("/environments/{environment}/edit", environments::edit);
route.put("/environments/{environment}", environments::update);
route.delete("/environments/{environment}", environments::destroy);
```

### 3. The pages

- `Environments/Edit.tsx`: a `BackLink` to Environments, then a heading row with
  "Edit environment" and an outline Delete button. The form puts to
  `/environments/{key}`: Key as a disabled `Input` with "Fixed when the environment was
  created.", then Description, with Cancel and "Save changes".
- Delete opens a `Dialog` titled "Delete `{key}`?" that says every flag's on/off state
  in it goes too and that it can't be undone. "Delete environment" in red calls
  `router.delete`, the same way `Flags/Show`'s `DeleteFlag` does.
- `Environments/Index.tsx`: each row gets `href={`/environments/${key}/edit`}` and
  `title={key}`, like the flags list.

### 4. Tests

| Test                                            | Checks                                                  |
|-------------------------------------------------|---------------------------------------------------------|
| A guest is sent from the edit form to sign in   | Redirect to `/login`                                    |
| The edit form renders                           | `Environments/Edit` with `environment.key` and `description` |
| An update saves the description                 | Redirect to `/environments`, the new description saved  |
| An empty description clears it                  | `description` is `NULL`                                 |
| The key cannot change                           | Sending `key=renamed` keeps the key, and no `renamed` row exists |
| A description over 1000 characters is rejected  | Invalid on `description`                                |
| Delete removes the environment                  | Redirect to `/environments`, the row is gone, others stay |
| Unknown keys are not found                      | 404 on edit, update and delete                          |

### 5. Browser check

Signed in as `test@example.com`:

- Click `staging` in the list, change its description, save, and see it in the list.
- Open `production`'s form and see the key disabled.
- Delete `qa` (from CQR-209's check, or a new one) after cancelling the dialog once.
- Delete the rest to see the list's empty state, CQR-209's open item, then run
  `laravel migrate:fresh --seed` to restore the seed data.

## Risks

- **`update!(environment { ..input })` with no explicit field.** CQR-209 showed
  `create!` takes a bare spread. If `update!` doesn't, name `description` before it.

## As-built notes

Built as planned. `update!(environment { ..input })` compiled with no explicit field, so
the risk above didn't happen, and the browser check matched the plan.
