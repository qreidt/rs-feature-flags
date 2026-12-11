# Plan: Put flags in projects and filter the flags list

CQR-242. Planned 2026-12-09. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small to medium, about 3 hours. The data exists since CQR-240; this is a
form field, a query filter and a line on the flag page.

## What changes

| Area             | Today                              | After this cycle                                                   |
|------------------|------------------------------------|--------------------------------------------------------------------|
| Flag forms       | Key, type, description, default    | Plus Project, "No project" first, changeable on edit               |
| `/flags`         | Every flag                         | A Project column and a filter: all, one project, or none           |
| `/flags?project=`| Ignored                            | `checkout`, `none`, or an unknown key showing "No project called {key}" |
| Flag page        | Key and type badge                 | The project under the title, linking to its filtered list          |
| Project keys     | `create` reserved                  | `none` reserved too, since `?project=none` means no project        |

## Approach

### 1. Choosing a project

- `NewFlag` and `EditFlag` gain `project_id: Option<u64>` with
  `exists(Project::id).message("Choose a project from the list.")`. The select's
  "No project" option sends an empty value, which saves as null, like an empty
  description. Both inputs fill `Flag`, so `create!` and `update!` write it with no
  handler change; on edit the project can change or go.
- `flags::create` and `flags::edit` pass `projects`, by name, for the select.
- `Flags/Create` and `Flags/Edit`: a Project `Select` after Description, "No project"
  first, then each project by name. Hint: "Group it with related flags. You can
  change it later." On edit its default is the flag's project.
- `flags::show` loads `Flag::project`. `Flags/Show` puts it under the title: the
  project's name linking to `/flags?project={key}`, or "No project" in muted text.

### 2. Filtering the list

```rust
#[laravel::query]
#[derive(Serialize)]
pub struct FlagFilter {
    #[validate(max_length(64))]
    project: Option<String>,
}
```

- `flags::index(Query(filter))`: no `project` lists every flag; `none` filters
  `Flag::project_id.is_null()`; any other key filters
  `has_where(Flag::project, Project::key.eq(key))`, so an unknown key lists nothing
  with no separate lookup. The paginator `appends(&filter)`, so page 2 keeps it. The
  page also gets `projects`, by name, and `filter`.
- `Flags/Index`:
  - A filter `Select` beside the heading, shown when there are projects or a filter
    is set: "All projects", each project, "No project". Changing it visits `/flags`
    with the new `project`, or none for all.
  - A Project column, when there are projects: the name, or "—".
  - With no flags: unfiltered, the existing empty state; for an unknown key, "No
    project called {key}."; for `none`, "Every flag is in a project."; for a
    project, "No flags in {name} yet."
- `NewProject` reserves `none` beside `create`: "The keys create and none are
  reserved." Otherwise a project keyed `none` could never be filtered to.

## Tests

In `tests/flags.rs`:

| Test                                          | Checks                                                       |
|-----------------------------------------------|--------------------------------------------------------------|
| The forms list projects by name               | `projects` on create and edit                                |
| A flag saves with a project or with none      | `project_id` set, and an empty value saved as null           |
| The project changes on edit, or goes          | From `checkout` to `search`, then to none                    |
| An unknown project is a field error           | On create and edit, with nothing saved or changed            |
| The flag page carries its project             | `flag.project.key`, and null with none                       |
| The list filters by project                   | All, `checkout`, `none`; `projects` and `filter` in the props |
| An unknown project lists nothing              | Zero flags and the key echoed in `filter`                    |
| A filtered list keeps its filter on page 2    | The next link's URL holds `project=checkout`                 |

`tests/projects.rs`' bad-input test adds `none`, and `create`'s message changes.

## Risks

- **Empty select value to `Option<u64>`.** If an empty string doesn't become `None` for
  a number, the "No project" option fails validation. Then the field becomes
  `Option<String>` holding the key, checked with `exists(Project::key)`, and the
  handler maps it to the id.
- **`has_where` on a `BelongsTo`.** The docs show it on `has_many` and `has_one`. If it
  doesn't take a `BelongsTo`, the key is looked up first and the list filters on its
  id, or on nothing when the key is unknown.
