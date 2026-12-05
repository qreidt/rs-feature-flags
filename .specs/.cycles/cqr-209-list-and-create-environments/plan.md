# Plan: List and create environments

CQR-209. Planned 2026-12-05. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 3 hours. The same shape as CQR-204's list and CQR-206's create
form, with two fields and no pagination.

## What changes

| Area                          | Today                              | After this cycle                                       |
|-------------------------------|------------------------------------|--------------------------------------------------------|
| Handlers, `src/http/handlers/`| `dashboard`, `flags`, `session`    | Plus `environments`: `index`, `create`, `store`        |
| Routes, `src/routes/web.rs`   | Flags and the dashboard            | Plus `GET /environments`, `GET /environments/create` and `POST /environments`, behind `Authenticate` |
| Pages                         | `Flags/*`, `Dashboard`, `Auth/Login` | Plus `Environments/Index` and `Environments/Create`  |
| Types                         | `User`, `Flag`, `ValueType`, `Paginator` | Plus `Environment`                               |
| Feature tests                 | 57                                 | Plus the HTTP tests in `tests/environments.rs`         |

## Approach

### 1. The handlers

`src/http/handlers/environments.rs`, registered in `handlers/mod.rs`:

```rust
#[laravel::input(fills = Environment)]
#[validate(authenticated)]
pub struct NewEnvironment {
    #[validate(
        bail,
        required,
        max_length(64),
        regex(r"\A[a-z][a-z0-9_.-]*\z").message("…the same message as NewFlag…"),
        not_one_of("create").message("The key create is reserved."),
        unique(Environment::key),
    )]
    pub key: String,
    #[validate(max_length(1000))]
    pub description: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let environments = Environment::query().order_by(Environment::id.asc()).get().await?;

    Ok(inertia::render("Environments/Index", props! { environments }))
}

pub async fn create() -> Page {
    inertia::render("Environments/Create", ())
}

pub async fn store(Valid(input): Valid<NewEnvironment>) -> laravel::Result<Redirect> {
    create!(Environment { ..input }).await?;

    Ok(redirect!(index))
}
```

- The key rules repeat `NewFlag`'s attribute rather than share it. Two copies of one
  attribute are clearer than a helper the validation macro may not accept.
- `store` returns to the list, since there is no environment page (decision 1).

### 2. The routes

In the `Authenticate` group, after the flag routes:

```rust
route.get("/environments", environments::index);
route.post("/environments", environments::store);
route.get("/environments/create", environments::create);
```

There is no `/environments/{environment}` route yet. CQR-210 adds edit, update and
delete after `/environments/create`.

### 3. The pages

- `resources/js/types/index.ts`: `Environment` with `id`, `key`, `description`
  (`string | null`), `created_at` and `updated_at`.
- `Environments/Index.tsx`: a `Heading` with a "Create environment" button, then a
  Catalyst `Table` with Key (monospace, medium), Description (zinc, truncated, a dash
  when empty) and Created (`dateStyle: 'medium'`, like the flags list). With none, an
  `EmptyState` with the 24px outline `Square3Stack3DIcon`, the sidebar's icon, and a
  "Create environment" action. Rows don't link anywhere yet.
- `Environments/Create.tsx`: a `BackLink` to Environments, a `Heading`, and a `Form`
  posting to `/environments` with Key (monospace, `maxLength={64}`, autofocus, the
  format and "It can't change later." in its `Description`) and Description (a
  `Textarea`), with Cancel and "Create environment" buttons. Errors show under each
  field.
- Both attach `AppLayout`. Its `isCurrent` already matches `/environments` and any path
  under it, so the sidebar item is current with no change.

### 4. Tests

In `tests/environments.rs`, after the model tests:

| Test                                         | Checks                                                     |
|----------------------------------------------|------------------------------------------------------------|
| A guest is sent to sign in                   | `/environments` and `/environments/create` redirect to `/login` |
| Environments are listed oldest first         | Three created in order come back in that order, as `Environments/Index` |
| An empty list has no environments            | `environments` has 0 items                                 |
| The create form renders                      | `Environments/Create`                                      |
| Creating saves and returns to the list       | Key and description saved, redirect to `/environments`     |
| An empty description saves as null           | `description` is `NULL`                                    |
| Bad keys are rejected                        | Uppercase, a leading digit, a space, `create`, a taken key, empty and 65 characters each fail on `key`, and nothing new is saved |

### 5. Browser check

Run `laravel migrate:fresh --seed` (the local database holds only seed data), sign in as
`test@example.com`, then:

- Open Environments from the sidebar: the three seeded environments, oldest first, and
  the item is current.
- Create `qa` with a description, land on the list with it last.
- Submit `QA` and `create` to see the key errors under the field.
- Check the list and form in dark mode.

## Risks

- **`create!(Environment { ..input })` with no explicit field.** The docs show a spread
  after explicit fields. If the macro needs one, pass `key: input.key` before the
  spread.

## As-built notes

Built as planned. `create!(Environment { ..input })` compiled with no explicit field, so
the risk above didn't happen, and the browser check matched the plan.
