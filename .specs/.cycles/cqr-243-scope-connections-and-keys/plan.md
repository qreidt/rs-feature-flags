# Plan: Limit an SDK connection or API key to one project

CQR-243. Planned 2026-12-09. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 4 hours. The connection half and the key half mirror each
other, and both reuse CQR-240's foreign key pattern and CQR-242's project select.

## What changes

| Area                | Today                         | After this cycle                                                         |
|---------------------|-------------------------------|--------------------------------------------------------------------------|
| `sdk_connections`, `api_keys` | Environment only    | Plus a nullable `project_id`, refusing the project's delete              |
| Payload             | Every flag in the environment | A scoped connection's: only its project's flags                          |
| `POST /api/evaluations` | Every flag                | A scoped key's: only its project's flags                                 |
| Payload cache key   | `sdk:payload:{env}:{version}` | `sdk:payload:{env}:{project id or all}:{version}`                       |
| Create forms        | Name, environment             | Plus Project, "All projects" first, fixed once created                   |
| Lists and pages     | Environment badge             | Plus a project badge for a scoped connection or key                      |
| Deleting a project  | Refused while flags use it    | Also while a connection or key does, and the dialog lists each           |

## Approach

### 1. Data

- Two forward migrations, `add_project_to_sdk_connections_table` and
  `add_project_to_api_keys_table`, each `foreign_id("project_id").nullable().constrained()`
  with no `on_delete`, as `flags` has.
- `SdkConnection` and `ApiKey` gain `project_id: Option<u64>` and
  `#[belongs_to] project: BelongsTo<Option<Project>>`. `Project` gains
  `#[has_many] sdk_connections` and `api_keys`, for counting.
- `ApiKey::issue(environment, project, name)` takes `project: Option<&Project>`. Every
  existing caller passes `None`.

### 2. Scoped flag definitions

```rust
pub async fn for_environment(environment: &Environment, project_id: Option<u64>)
    -> laravel::Result<BTreeMap<String, FlagDefinition>>
```

With `Some(id)` the flags query adds `Flag::project_id.eq(id)`, which leaves out flags
in no project. `sdk_payloads::show` passes `connection.project_id` and builds the key
`sdk:payload:{environment_id}:{project_id or "all"}:{version}`; `evaluations::store`
passes `key.project_id`. The payload and evaluation shapes don't change. A flag's
`Updated` already bumps the version, so moving it shows on the next request.

### 3. Forms and badges

- `NewSdkConnection` and `NewApiKey` take `project_id: Option<u64>` with
  `exists(Project::id).message("Choose a project from the list.")`. `EditSdkConnection`
  has no such field, so the project stays as created. `api_keys::store` finds the
  project and passes it to `issue`.
- `sdk_connections::create` and `api_keys::create` pass `projects` by name.
- `ProjectSelect` (CQR-242) takes the empty option's label and the hint as props. The
  two create forms use "All projects" and "Fixed once created, like the environment."
- `components/project-badge.tsx`: a badge with the project's name. The connection list
  and the key list show it beside the environment badge, from `.with(…::project)`.
  The connection page adds a Project row, the badge or "All projects", and the
  connection's edit form shows it read-only, as it does the environment.

### 4. Deleting a used project

- `projects::destroy` counts flags, SDK connections and API keys, and refuses with
  "Move or delete its 3 flags, 1 SDK connection and 2 API keys first.", listing only
  the non-zero ones.
- `projects::edit` loads all three counts. `Projects/Edit`'s dialog lists each one in
  use under "Move or delete what uses it first:", linking to `/flags?project={key}`,
  `/sdk-connections` and `/api-keys`.

## Tests

| File                    | Test                                                   |
|-------------------------|--------------------------------------------------------|
| `tests/sdk_payloads.rs` | A scoped connection serves only its project's flags, an unscoped one every flag |
| `tests/sdk_payloads.rs` | Moving a flag out of the project drops it from the next payload, and into it adds it |
| `tests/sdk_payloads.rs` | Scoped and unscoped payloads of one environment cache apart |
| `tests/sdk_connections.rs` | Creating with a project, an unknown project refused, the project ignored on update, `projects` on the form, the project on the list and page |
| `tests/api_evaluations.rs` | A scoped key evaluates only its project's flags     |
| `tests/api_keys.rs`     | Creating with a project, an unknown project refused, `projects` on the form, the project on the list |
| `tests/projects.rs`     | A project used by a connection or a key isn't deleted, with the message; the edit form's three counts |

## Risks

- **The cache in tests.** If the test cache doesn't keep values between requests, the
  "cache apart" test proves nothing. Check `the_payload_is_cacheable` and
  `a_second_request_comes_from_the_cache` first and use the same setup.
