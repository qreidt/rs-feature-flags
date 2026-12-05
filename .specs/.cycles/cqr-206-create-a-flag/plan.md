# Plan: Create a flag

CQR-206. Planned 2026-12-05. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 3 hours. The first form that writes a model, and the first
validation with database rules.

## What changes

| Area                        | Today                              | After this cycle                                                 |
|-----------------------------|------------------------------------|------------------------------------------------------------------|
| Routes, `src/routes/web.rs` | `GET /flags`, `GET /flags/{flag}`  | Plus `GET /flags/create` and `POST /flags`                       |
| Handlers                    | `flags::index`, `flags::show`      | Plus `flags::create`, `flags::store` and the `NewFlag` input     |
| `ValueType`                 | `parse`                            | Plus `expected`, the words for the default value error           |
| Frontend                    | `Flags/Index`, `Flags/Show`        | Plus `Flags/Create`. The list's empty state gets a Create button |
| Feature tests               | 37                                 | Plus the create rows in `tests/flags.rs`                         |

## Approach

### 1. The input

```rust
#[laravel::input(fills = Flag)]
#[validate(authenticated)]
pub struct NewFlag {
    #[validate(
        bail,
        required,
        max_length(64),
        regex(r"\A[a-z][a-z0-9_.-]*\z").message("..."),
        not_one_of("create").message("..."),
        unique(Flag::key),
    )]
    pub key: String,
    #[validate(required)]
    pub value_type: ValueType,
    #[validate(max_length(1000))]
    pub description: Option<String>,
    #[fill(skip)]
    pub default_value: Option<String>,
}
```

- `bail` stops at the first failing rule, so a malformed key never reaches the
  `unique` query.
- The regex message: "The key may only use lowercase letters, digits, dashes,
  underscores and dots, and must start with a letter."
- The reserved-key message: "The key create is reserved."
- `value_type` decodes into the `ValueType` enum, so anything but the four names
  fails validation.
- An empty description arrives as `null`, so it saves as `NULL`.
- `default_value` is `Option<String>` and skipped by the fill, since an empty string
  input arrives as `null`. The handler reads `None` as the empty string.

### 2. The handlers and routes

```rust
pub async fn create() -> Page {
    inertia::render("Flags/Create", ())
}

pub async fn store(Valid(input): Valid<NewFlag>) -> laravel::Result<Redirect> {
    let text = input.default_value.as_deref().unwrap_or_default();

    let Some(default_value) = input.value_type.parse(text) else {
        invalid!(default_value => format!("The default value must be {}.", input.value_type.expected()));
    };

    let flag = create!(Flag { default_value, ..&input }).await?;

    Ok(redirect!(show, &flag))
}
```

`ValueType::expected` returns "true or false", "text", "a number" or "valid JSON".
CQR-207 reuses it.

Routes, in the `Authenticate` group, with `/flags/create` before `/flags/{flag}`:

```rust
route.get("/flags", flags::index);
route.post("/flags", flags::store);
route.get("/flags/create", flags::create);
route.get("/flags/{flag}", flags::show);
```

### 3. The form

`resources/js/pages/Flags/Create.tsx`, on `AppLayout`, with a back link to the list
like the flag page. Inertia's `<Form action="/flags" method="post">`, as on the
sign-in page, with a Catalyst `Fieldset`:

- **Key:** `Input`, monospace, with a `Description` of the format.
- **Type:** `Select` with the four types. The page keeps the selected type in state.
- **Description:** `Textarea`, optional.
- **Default value:** `DefaultValueInput`, keyed by type so it resets when the type
  changes:
  - boolean: `SwitchField` with a `Switch`, plus a hidden `default_value` input of
    `true` or `false`. Starts off.
  - string: `Input`.
  - number: `Input type="number" step="any"`, starting at `0`.
  - json: `Textarea`, monospace, starting at `{}`.
- `ErrorMessage` under each field, and a "Create flag" `Button`, disabled while
  `processing`. A "Cancel" plain button back to `/flags`.

`DefaultValueInput` lives in `resources/js/components/default-value-input.tsx`, so
CQR-207's edit form can reuse it with a starting value.

The list's empty state gets a "Create flag" action.

### 4. Tests

In `tests/flags.rs`:

| Test                                   | Checks                                                                  |
|----------------------------------------|-------------------------------------------------------------------------|
| A guest is sent to sign in             | `GET /flags/create` redirects to `/login`                               |
| The form renders                       | `GET /flags/create` renders `Flags/Create`, not the flag page for `create` |
| Each type saves                        | One post per type saves the typed value and redirects to `/flags/<key>` |
| An empty description saves as `NULL`   | `description` is `null` in the database                                 |
| A bad key format is rejected           | `Checkout`, `1-flag` and `has space` each fail on `key`, nothing saved  |
| The reserved key is rejected           | `create` fails on `key`                                                 |
| A duplicate key is rejected            | An existing key fails on `key`                                          |
| A mismatched default value is rejected | `abc` for number, `yes` for boolean and `{bad` for json fail on `default_value` |
| An unknown type is rejected            | `value_type=date` fails on `value_type`                                 |

### 5. Browser check

Create one flag of each type through the form, see each land on its page, then trigger
each error: a bad key, `create`, a duplicate and bad JSON. Switch types and see the
default value input change.

## Risks

- **Route precedence.** If the router tried `/flags/{flag}` first, `/flags/create`
  would 404 as an unknown flag. The "form renders" test catches it.
- **Empty strings.** If an empty input arrived as `""` rather than `null`, the
  description would save as `""`. The test for it catches that.

## As-built notes

Recorded 2026-12-05.

1. **The type check is a validation rule.** The plan, like the ticket, checked the
   default value in the handler with `invalid!`. That runs only after every rule
   passes, so in the browser a bad key hid a bad default value until the next submit.
   `FitsValueType` in `flags.rs` now runs with the other rules and reads the
   request's `value_type`. It takes an optional fixed type, so CQR-207's edit form can
   check against the stored type. The handler keeps its `parse` and `invalid!` as a
   fallback, and the "every error shows at once" test covers the change. Commits
   `fix(CQR-206): report a bad default value with the other errors` and
   `test(CQR-206): cover an empty number default`.
2. **Catalyst's `Switch` has no `invalid` prop.** A boolean default can't fail anyway,
   since the switch always sends `true` or `false`.
3. **An error outlives a type switch.** After a failed submit, switching types keeps
   the old message under the new input until the next submit. Left as is.
4. **The dev server restarts on each Rust change,** and sessions live in memory
   locally, so the browser check signed in again after each restart.
