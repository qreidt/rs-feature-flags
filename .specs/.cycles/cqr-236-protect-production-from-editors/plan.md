# Plan: Protect production from editors

CQR-236. Planned 2026-12-07. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small to medium, about 4 hours. One column and its form field, then one policy
ability swapped in at the six places CQR-235 checks `FlagPolicy::update` for an
environment's writes.

## What changes

| Area                    | Today                                   | After this cycle                                                   |
|-------------------------|-----------------------------------------|--------------------------------------------------------------------|
| `environments`          | `key`, `description`                    | Adds `protected`, false by default                                 |
| Environment forms       | Key and description                     | Adds a "Protected" switch                                          |
| Environments list       | Key, description, created               | A lock badge beside a protected environment's key                  |
| Switch, rule, move and rollout writes | `FlagPolicy::update`      | `FlagPolicy::update_environment`: editors only where unprotected   |
| Flag page               | Every environment's controls for editors | A protected one shows its state and a lock message to editors     |
| Seeder                  | Three environments                      | `production` protected                                             |

## Approach

### 1. The column

Migration `add_protected_to_environments_table`:

```rust
tx.schema()
    .alter("environments", |table| {
        table.boolean("protected").default(false);
    })
    .await?;
```

No backfill (decision 3). `Environment` gains `#[default] pub protected: bool`, so
`create!` without it reads back `false`, as `User::role` does. `EnvironmentFactory`
gets a `protected()` state for tests.

### 2. The forms

`NewEnvironment` and `EditEnvironment` gain `#[serde(default)] pub protected: bool`. A
browser leaves an unticked switch out of the form, as the guide's checkbox section
says, so a missing field means unprotected, and saving the edit form with the switch off
unprotects. Both pages add a `SwitchField` named `protected` below the description:
"Protected", described "Only admins can change flags here." The edit form starts from
`environment.protected`.

The list puts a zinc `Badge` with a `LockClosedIcon` and "Protected" beside the key.

### 3. The policy

```rust
/// Editors may change a flag's switch, rules, order and rollouts only where the environment
/// isn't protected.
pub fn update_environment(user: &User, _flag: &Flag, environment: &Environment) -> bool {
    user.is_admin() || (user.can_edit() && !environment.protected)
}
```

`flag.rs` imports `Environment`. Where each write checks it:

| Route                                         | Check                                                                            |
|-----------------------------------------------|----------------------------------------------------------------------------------|
| `PUT /flags/{flag}/environments/{environment}` | `ToggleEnvironment`: `authorize(FlagPolicy::update_environment, route("flag"), route("environment"))` |
| `POST` and `PUT` rules                        | `NewTargetingRule`'s `authorize` loads both and calls `request.can(.., (&flag, &environment))` |
| `GET` rule create and edit, `DELETE` a rule   | `user.authorize(FlagPolicy::update_environment, (&flag, &environment))`          |
| `PUT .../position`, `PUT .../rollout`         | `MoveRule`, `NewRollout`: as `ToggleEnvironment`                                 |

Flag create, edit and delete keep `FlagPolicy::create`, `update` and `delete`.

### 4. The flag page

`flags::show` takes the user and adds a prop, `changeable_environments`: the keys of the
environments where `user.can(FlagPolicy::update_environment, (&flag, environment))`. The
page asks it per environment, so the policy stays the only place that knows the rule.

`EnvironmentRules` gets `canChange` in place of `canEdit`:

- With it: the switch, rule controls and Add rule, as today.
- Without it: the On or Off badge from CQR-235, and the rules' sentences. If the user
  manages flags (`auth.can.manage_flags`), a line under the badge reads "Only admins can
  change {environment}." after a `LockClosedIcon`. A viewer, who changes no environment,
  doesn't get it.

### 5. The seeder

The `environments` seeder's list gains a third column, so `production` is created with
`protected: true` and the other two with `false`.

### 6. Tests

`tests/environments.rs`:

| Test                                                | Checks                                                        |
|-----------------------------------------------------|---------------------------------------------------------------|
| The seeder protects production only                 | `production` true, `development` and `staging` false          |
| A new environment is unprotected                    | `POST` without the field                                      |
| An admin creates a protected environment            | `POST` with `protected: true`                                 |
| An admin protects and unprotects an environment     | `PUT` with `true`, then without the field                     |
| The edit form gets `protected`                      | The prop                                                      |
| An editor can't protect an environment              | `PUT` with `protected: true` is a 403, the row unchanged      |

`tests/roles.rs`, on a world with a protected environment beside the unprotected one:

| Test                                                         | Checks                                                     |
|--------------------------------------------------------------|------------------------------------------------------------|
| An editor gets a 403 in a protected environment              | Switch, add, edit, delete, move and rollout writes, and the rule create and edit pages, each a 403; nothing changed |
| An editor still changes an unprotected environment           | The same writes on staging redirect                         |
| An admin changes a protected environment                     | The same writes on production redirect                      |
| The flag page lists the environments each role can change    | `changeable_environments` per role                          |

## Known gap

An editor can still edit a flag's default value or delete the flag, which changes what a
protected environment serves. The ticket scopes protection to the environment's own
switch, rules, order and rollouts, and feature 8's drafts revisit flag-wide changes.
`architecture.md` records it under known technical gaps.

## Risks

- **A switch in a `<Form>`.** Headless UI's `Switch` with a `name` renders a hidden input
  holding `on` when checked. The guide says forms send `"on"` for a checkbox, and the
  sign-in page's `remember` decodes that way, but it's the first switch in a form here.
  The browser check saves one both ways.
- **`route("environment")` beside `route("flag")`.** The guide lists several `route`
  arguments in method order. If the macro rejects it, the three inputs get a hand-written
  `authorize` like `NewTargetingRule`'s.
