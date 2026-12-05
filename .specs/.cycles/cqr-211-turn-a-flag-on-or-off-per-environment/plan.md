# Plan: Turn a flag on or off per environment

CQR-211. Planned 2026-12-05. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 3 hours. The first relationship in the app, the first nested
handler module and the first upsert.

## What changes

| Area                          | Today                                  | After this cycle                                         |
|-------------------------------|----------------------------------------|----------------------------------------------------------|
| Migrations                    | `users`, `cache`, `jobs`, `flags`, `environments` | Plus `flag_environments`                      |
| Models                        | `User`, `Flag`, `Environment`          | Plus `FlagEnvironment` and its factory. `Flag` gets `#[has_many] flag_environments` |
| Handlers                      | `flags`, `environments`, ...           | Plus `flags::environments::update`, in `src/http/handlers/flags/environments.rs` |
| Routes                        |                                        | Plus `PUT /flags/{flag}/environments/{environment}`      |
| `flags::show`                 | The flag                               | The flag with its `flag_environments`, plus every environment |
| `Flags/Show.tsx`              | Key, type, description list            | Plus an Environments section with a switch each          |
| Seeders                       | `flags` adds four flags                | Plus `checkout-redesign` on in `development`, when it exists |
| Feature tests                 | 72                                     | Plus `tests/flag_environments.rs`                        |

## One difference from the ticket

The ticket names the handler file `src/http/handlers/flag_environments.rs`. The
installed `routing.md` nests a sub-resource in its parent's module instead ("Nest a
resource in its parent's module"): `src/http/handlers/flags/environments.rs`, declared
with `pub mod environments;` in `flags.rs`, so the handler reads
`flags::environments::update` and the URI is the same
`/flags/{flag}/environments/{environment}`. This follows the framework docs, which
AGENTS.md puts first, and keeps AGENTS.md's "focused sub-resource handler module".

## Approach

### 1. The migration

```rust
tx.schema()
    .create("flag_environments", |table| {
        table.id();
        table.foreign_id("flag_id").constrained().cascade_on_delete();
        table.foreign_id("environment_id").constrained().cascade_on_delete();
        table.boolean("enabled").default(false);
        table.timestamps();
        table.unique(["flag_id", "environment_id"]);
    })
    .await
```

### 2. The model

`src/models/flag_environment.rs`:

```rust
#[model]
pub struct FlagEnvironment {
    pub id: u64,
    pub flag_id: u64,
    pub environment_id: u64,
    #[default]
    pub enabled: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub flag: BelongsTo<Flag>,
    #[belongs_to]
    pub environment: BelongsTo<Environment>,
}

#[factory(FlagEnvironment)]
pub struct FlagEnvironmentFactory;

impl FlagEnvironmentFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<FlagEnvironment> {
        create!(FlagEnvironment {
            flag: Flag::factory(),
            environment: Environment::factory(),
            enabled: true,
        })
    }
}
```

- The factory makes an *on* row, since an off row means the same as no row
  (decision 2) and tests that need one pass `enabled: false`.
- `Flag` gets `#[has_many] pub flag_environments: HasMany<FlagEnvironment>`. Unloaded
  relationships are left out of the JSON, so the flags list and forms don't change.

### 3. The toggle

`src/http/handlers/flags/environments.rs`:

```rust
#[laravel::input]
#[validate(authenticated)]
pub struct ToggleEnvironment {
    #[validate(required)]
    pub enabled: bool,
}

pub async fn update(flag: Flag, environment: Environment, Valid(input): Valid<ToggleEnvironment>) -> laravel::Result<Redirect> {
    FlagEnvironment::upsert(
        [row!(FlagEnvironment { flag: &flag, environment: &environment, enabled: input.enabled })],
        [FlagEnvironment::flag_id, FlagEnvironment::environment_id],
        [FlagEnvironment::enabled],
    )
    .await?;

    Ok(redirect!(super::show, &flag))
}
```

- One statement, on the unique pair, so two quick flips can't write two rows.
- Route, after the flag routes:
  `route.put("/flags/{flag}/environments/{environment}", flags::environments::update);`
- Both models bind by key. No relationship joins `Flag` and `Environment` directly, so
  the binding isn't scoped, which is right: any flag pairs with any environment.

### 4. The flag page

`flags::show` becomes:

```rust
pub async fn show(mut flag: Flag) -> laravel::Result<Page> {
    flag.load(Flag::flag_environments).await?;
    let environments = Environment::query().order_by(Environment::id.asc()).get().await?;

    Ok(inertia::render("Flags/Show", props! { flag, environments }))
}
```

- The rows ride on `flag.flag_environments`, the same shape CQR-212's list will load
  with `.with(Flag::flag_environments)`.
- Types: `FlagEnvironment` (`id`, `flag_id`, `environment_id`, `enabled`, dates), and
  `Flag` gains `flag_environments?: FlagEnvironment[]`, present only when loaded.
- `Flags/Show.tsx`, below the description list: a `Subheading` "Environments" and a
  short line on what off means, then one `SwitchField` per environment, its key in
  monospace as the `Label` and its description as the `Description`. A switch is on
  when the flag has a row for that environment with `enabled`. Flipping it calls
  `router.put(url, { enabled }, { preserveScroll: true })`. With no environments, a
  `Text` with a `TextLink` to `/environments`.

### 5. The seeder

The `flags` seeder keeps its four flags. After creating them it looks up
`development` and, when it exists, creates an on row for `checkout-redesign`. So
`laravel db:seed flags` still works on a database with no environments.

### 6. Tests

`tests/flag_environments.rs`:

| Test                                             | Checks                                                   |
|--------------------------------------------------|----------------------------------------------------------|
| The factory makes an on row                      | Saved with a flag and an environment, `enabled` true     |
| A pair is unique                                 | A second row for the same flag and environment fails     |
| Deleting a flag removes its rows                 | `DELETE /flags/{key}` leaves none                        |
| Deleting an environment removes its rows         | `DELETE /environments/{key}` leaves none                 |
| The seeder turns checkout-redesign on in development | `app.seed(seeders::database)`, then one on row        |
| A guest is sent to sign in                       | `PUT` redirects to `/login`                              |
| The flag page lists environments and states      | `environments` oldest first, `flag.flag_environments` with the one row |
| Turning a flag on saves a row                    | Redirect to `/flags/{key}`, one row, `enabled` true      |
| Flipping twice leaves one row                    | On, then off: one row, `enabled` false                   |
| Other environments are unchanged                 | On in `staging` leaves `production` with no row and `development` as it was |
| `enabled` is required                            | Invalid on `enabled`, no row                             |
| Unknown keys are not found                       | 404 for an unknown flag and for an unknown environment   |

The requests send JSON, `{"enabled": true}`, as Inertia's `router.put` does.

### 7. Browser check

After `laravel migrate:fresh --seed`, signed in as `test@example.com`:

- Open `checkout-redesign`: three switches, `development` on.
- Turn `staging` on and `development` off, reload, and see both stick, with the page
  keeping its scroll.
- Open a flag with no rows: all off.
- Delete every environment, see the line linking to `/environments`, then reseed.

## Risks

- **`row!` with relationship fields.** The docs say `insert` and `upsert` take an
  existing parent as `user: &user`. If `row!` wants the `_id` columns instead, pass
  `flag_id: flag.id` and `environment_id: environment.id`.
- **Scoped bindings.** If the framework tries to scope `{environment}` under `{flag}`,
  the route needs `.without_scoped_bindings()`. The 404 and toggle tests will show it.

## As-built notes

1. **A guest's toggle is a redirect only on an Inertia visit.** A plain JSON `PUT`
   from a guest gets `401`, which is right for a JSON client. Inertia's router sends
   `x-inertia: true` and an HTML `accept`, and that gets the redirect to `/login`, so
   the guest test sends those headers.
