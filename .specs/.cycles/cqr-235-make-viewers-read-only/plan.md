# Plan: Make viewers read-only

CQR-235. Planned 2026-12-07. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 5 hours. Four small policies, then one line per write route, then
the pages.

## What changes

| Area            | Today                                   | After this cycle                                                      |
|-----------------|-----------------------------------------|-----------------------------------------------------------------------|
| Policies        | None                                    | `FlagPolicy`, `EnvironmentPolicy`, `SdkConnectionPolicy`, `ApiKeyPolicy` |
| Write routes    | Any signed-in user                      | The policy decides. A denied request is a 403 before validation       |
| Form pages      | Any signed-in user                      | The same ability as their submit, so a viewer can't open `/flags/create` |
| Shared props    | `auth.user`                             | Adds `auth.can`, four booleans                                        |
| Pages           | Every control for everyone              | Controls hidden by `auth.can`. Viewers see On and Off badges          |
| Test attributes | Any signed-in user                      | Unchanged                                                             |

## Approach

### 1. Policies

Each in its model's file, between the model and its factory, re-exported from
`models/mod.rs`:

```rust
#[policy]
impl FlagPolicy {
    pub fn create(user: &User) -> bool { user.can_edit() }
    pub fn update(user: &User, _flag: &Flag) -> bool { user.can_edit() }
    pub fn delete(user: &User, _flag: &Flag) -> bool { user.can_edit() }
}
```

`SdkConnectionPolicy` is the same over `SdkConnection`. `EnvironmentPolicy` and
`ApiKeyPolicy` use `user.is_admin()`. `update` and `delete` take the record even though
today's answer doesn't read it: CQR-236's `update_environment` will, and checking the
record keeps every call site in the shape the guide shows.

### 2. Where each route checks

Inputs authorize before they validate, so a viewer's empty form gets a 403, not field
errors. Routes with no input check in the handler.

| Route                                                    | Check                                                               |
|----------------------------------------------------------|---------------------------------------------------------------------|
| `POST /flags`                                            | `NewFlag`: `#[validate(authorize(FlagPolicy::create))]`              |
| `PUT /flags/{flag}`                                      | `EditFlag`'s own `authorize`: `request.can(FlagPolicy::update, &flag)` |
| `DELETE /flags/{flag}`                                   | `flags::destroy`: `user.authorize(FlagPolicy::delete, &flag)`        |
| `PUT /flags/{flag}/environments/{environment}`           | `ToggleEnvironment`: `authorize(FlagPolicy::update, route("flag"))`  |
| `POST` and `PUT` rules                                   | `NewTargetingRule`'s own `authorize`, like `EditFlag`                |
| `DELETE` a rule                                          | `rules::destroy`: `FlagPolicy::update`                               |
| `PUT .../position`, `PUT .../rollout`                    | `MoveRule`, `NewRollout`: `authorize(FlagPolicy::update, route("flag"))` |
| `POST /environments`, `PUT`, `DELETE`                    | `NewEnvironment`, `EditEnvironment`, then `environments::destroy`    |
| `POST /sdk-connections`, `PUT`, `DELETE`                 | `NewSdkConnection`, `EditSdkConnection`, then `sdk_connections::destroy` |
| `POST /api-keys`, `DELETE`                               | `NewApiKey`, then `api_keys::destroy`                                |
| `GET` create and edit pages                              | The handler, with the ability its form submits to                    |
| `POST /flags/{flag}/evaluations`                         | Unchanged: `#[validate(authenticated)]`                              |

The form pages are a choice of this plan, not the ticket's: a viewer who opens
`/flags/create` would only get a form that fails on submit. The pages hide their links
anyway.

### 3. Shared abilities

`HandleInertiaRequests::share` asks the policies rather than the role, so the two can't
drift:

```rust
"can": {
    "manage_flags": request.can(FlagPolicy::create, ()).await?,
    "manage_environments": request.can(EnvironmentPolicy::create, ()).await?,
    "manage_sdk_connections": request.can(SdkConnectionPolicy::create, ()).await?,
    "manage_api_keys": request.can(ApiKeyPolicy::create, ()).await?,
},
```

A guest gets four `false`. The types add `Can` and `auth.can` to the shared props.

### 4. Pages

Each page reads `usePage().props.auth.can`:

- `Flags/Index`: Create flag, in the header and the empty state, needs `manage_flags`.
- `Flags/Show`: Edit and Delete, every environment's switch, Add rule, the move arrows,
  each rule's Edit and its rollout field need `manage_flags`. Without it, each
  environment shows a green On or zinc Off badge where the switch was, and rollout rules
  keep their sentence ("to 25% of users by `id`"). Test attributes stays.
- `Environments/Index`: Create environment, and rows that link to the edit form, need
  `manage_environments`. A viewer's rows aren't links.
- `SdkConnections/Index` and `Show`: Create connection and Edit need
  `manage_sdk_connections`.
- `ApiKeys/Index`: Create key and each Delete need `manage_api_keys`.

The empty states keep their text and lose the button.

### 5. Tests

`tests/roles.rs`, with one flag holding a rule, an environment, a connection and a key:

| Test                                                 | Checks                                                         |
|------------------------------------------------------|----------------------------------------------------------------|
| A viewer gets a 403 from every write route           | 17 requests, each a 403, and nothing in the database changed   |
| A viewer gets a 403 from every form page             | The 7 create and edit pages                                    |
| A viewer can test attributes                         | `POST /flags/{key}/evaluations` redirects with evaluations     |
| An editor changes flags, rules and connections       | Create, edit, toggle, add, move, roll out and delete, each a redirect |
| An editor can't change environments or API keys      | Their 5 writes and 3 form pages, each a 403                    |
| An admin changes environments and API keys           | Each write redirects                                           |
| Pages share what each role can manage                | `auth.can` for a viewer, an editor, an admin and a guest       |

The existing suites already sign in as factory admins, so they cover the admin's flag,
rule and connection writes.

## Risks

- **`#[validate(authorize(..))]` with `route("sdk_connection")`.** The route parameter
  is `sdk_connection` and the handler names its argument `connection`. The guide binds
  by route name, so `route("sdk_connection")` is right.
- **`request.can` in the middleware.** It runs on every page, three times per policy
  check. Each is a call on an already-loaded user, with no query.
