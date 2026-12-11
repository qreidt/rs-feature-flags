# Plan: List, create, edit and delete projects at /projects

CQR-241. Planned 2026-12-09. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 4 hours. It copies the environment pages (CQR-209, CQR-210)
and the role checks of CQR-235.

## What changes

| Area        | Today                 | After this cycle                                                         |
|-------------|-----------------------|--------------------------------------------------------------------------|
| Sidebar     | No Projects           | Projects, between Flags and Environments, for every role                 |
| `/projects` | 404                   | The list by name, with each project's flag count                         |
| Forms       | —                     | Create (key, name, description) and edit (name, description), admins only |
| Delete      | Only through the database | From the edit page, refused while the project has flags              |
| `auth.can`  | Five abilities        | Adds `manage_projects`                                                   |

## Approach

### 1. The policy

`ProjectPolicy` in `src/models/project.rs`: `create`, `update` and `delete`, all
`user.is_admin()`. Reading needs no ability, as with environments. `HandleInertiaRequests`
shares `auth.can.manage_projects` from `create`.

### 2. The handler

`src/http/handlers/projects.rs`, in the `Authenticate` group:

```rust
#[laravel::input(fills = Project)]
#[validate(authorize(ProjectPolicy::create))]
pub struct NewProject {
    // The environment key's rules and messages, and `create` reserved for the form's URL.
    #[validate(bail, required, max_length(64), regex(..), not_one_of("create"), unique(Project::key))]
    pub key: String,
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(max_length(1000))]
    pub description: Option<String>,
}

#[laravel::input(fills = Project)]
#[validate(authorize(ProjectPolicy::update, route("project")))]
pub struct EditProject {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(max_length(1000))]
    pub description: Option<String>,
}
```

| Route                         | Action    | Does                                                               |
|-------------------------------|-----------|--------------------------------------------------------------------|
| `GET /projects`               | `index`   | `with_count(Project::flags)`, ordered by name                      |
| `GET /projects/create`        | `create`  | `ProjectPolicy::create`, then `Projects/Create`                    |
| `POST /projects`              | `store`   | `NewProject`, then back to the list                                |
| `GET /projects/{project}/edit`| `edit`    | `ProjectPolicy::update`, `load_count(Project::flags)`, `Projects/Edit` |
| `PUT /projects/{project}`     | `update`  | `EditProject`; no field can write the key                          |
| `DELETE /projects/{project}`  | `destroy` | `ProjectPolicy::delete`. With flags, a `project` error, "Move or delete its 3 flags first." ("its 1 flag" for one); else deletes and goes back to the list |

The count check in `destroy` gives the page a reason. A flag added between the check and
the delete still meets the foreign key, which refuses it.

### 3. The pages

- `Projects/Index.tsx`, like `Environments/Index`: "Create project" for admins, the
  shared `EmptyState` with none ("No projects yet"), and a table of Name, Key (mono),
  Description and Flags. Rows link to the edit form for admins. The count, "3 flags",
  "1 flag" or "0 flags", links to `/flags?project={key}` and sits above the row link.
  Until CQR-242 that list ignores the filter.
- `Projects/Create.tsx`, like `Environments/Create`: key with the same hint, name and
  description; "Create project".
- `Projects/Edit.tsx`, like `Environments/Edit`: the key fixed, name and description,
  "Save changes", and Delete. Delete opens a dialog titled "Delete {name}?". With flags
  it says "Move or delete what uses it first:", lists "3 flags", and offers only Close.
  Without, "This can't be undone.", Cancel and "Delete project". A `project` error from
  the server shows above the form.
- Sidebar: Projects with `FolderIcon`, between Flags and Environments.
- Types: `Project` with an optional `flags_count`, and `Can.manage_projects`.

### 4. Tests

In `tests/projects.rs`, beside CQR-240's model tests:

| Test                                         | Checks                                                       |
|----------------------------------------------|--------------------------------------------------------------|
| Guests go to sign in                         | Every route redirects to `/login`                            |
| Projects are listed by name with flag counts | As a viewer: order, `flags_count`, and an empty list         |
| The create form renders                      | For an admin                                                 |
| Creating saves and returns to the list       | An empty description saves as null                           |
| Bad input is rejected                        | The environment key's cases, a missing or long name, and nothing saved |
| Only admins write                            | An editor and a viewer get 403 from both forms and all three writes, with nothing changed |
| The edit form renders                        | With `flags_count`                                           |
| An update renames, and the key can't change  | A sent `key` is ignored                                      |
| Deleting an empty project                    | Gone, back to the list                                       |
| A project with flags isn't deleted           | The `project` error with the count, and the row stays        |
| Unknown keys are 404                         | On edit, update and delete                                   |

`tests/roles.rs`' shared-abilities test adds `manage_projects`.

## Risks

- **The count link inside a linked row.** Catalyst draws the row link as an
  `absolute inset-0` anchor in every cell. If the count link can't sit above it, rows
  stop linking and the name links to the edit form instead.
