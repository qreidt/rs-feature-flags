# Plan: Edit and delete a flag

CQR-207. Planned 2026-12-05. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 3 hours. The first update and delete in the repo, and the
first rule that reads the model the URL names.

## What changes

| Area                        | Today                                         | After this cycle                                           |
|-----------------------------|-----------------------------------------------|------------------------------------------------------------|
| Routes, `src/routes/web.rs` | Flags list, page, create and store            | Plus `GET /flags/{flag}/edit`, `PUT` and `DELETE /flags/{flag}` |
| Handlers                    | `index`, `create`, `store`, `show`            | Plus `edit`, `update`, `destroy` and the `EditFlag` input  |
| Frontend                    | `Flags/Create`, `Flags/Show`                  | Plus `Flags/Edit`. The flag page gets Edit and Delete      |
| `resources/js/lib/`         | `app-href.ts`                                 | Plus `default-value.ts`, a flag's value as input text, with a unit test |
| Feature tests               | 45                                            | Plus the edit and delete rows in `tests/flags.rs`          |

## Approach

### 1. The input

```rust
#[laravel::input(fills = Flag)]
pub struct EditFlag {
    #[validate(max_length(1000))]
    pub description: Option<String>,
    #[fill(skip)]
    pub default_value: Option<String>,
}

impl ValidatesRequest for EditFlag {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        Ok(request.authenticated().await?)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let flag: Flag = request.model("flag").await?;

        Ok(rules.field("default_value", [Rule::custom(FitsValueType(Some(flag.value_type)))]))
    }
}
```

- No `key` or `value_type` field, so `..&input` can't write them, whatever the request
  sends (decision 1).
- `FitsValueType(Some(..))` checks against the stored type, from CQR-206's rule.
- `request.model("flag")` loads the flag once per request, and the handler takes it
  too.

### 2. The handlers and routes

```rust
pub async fn edit(flag: Flag) -> Page {
    inertia::render("Flags/Edit", props! { flag })
}

pub async fn update(mut flag: Flag, Valid(input): Valid<EditFlag>) -> laravel::Result<Redirect> {
    let text = input.default_value.as_deref().unwrap_or_default();

    let Some(default_value) = flag.value_type.parse(text) else {
        invalid!(default_value => ...);
    };

    update!(flag { default_value, ..&input }).await?;

    Ok(redirect!(show, &flag))
}

pub async fn destroy(flag: Flag) -> laravel::Result<Redirect> {
    flag.delete().await?;

    Ok(redirect!(index))
}
```

Routes, in the `Authenticate` group:

```rust
route.get("/flags/{flag}/edit", flags::edit);
route.put("/flags/{flag}", flags::update);
route.delete("/flags/{flag}", flags::destroy);
```

### 3. The edit form

`resources/js/pages/Flags/Edit.tsx`, on `AppLayout`:

- `BackLink` to the flag's page, labelled with its key. Heading "Edit flag".
- `<Form action={`/flags/${key}`} method="put">` with a `Fieldset`:
  - Key and Type as disabled inputs, with the `Description` "Fixed when the flag was
    created." Disabled inputs aren't submitted.
  - Description: `Textarea` with the current text.
  - Default value: `DefaultValueInput` with the flag's type and `start` from
    `defaultValueText`.
- "Cancel" back to the flag page, and "Save changes".

`resources/js/lib/default-value.ts` exports `defaultValueText(type, value)`: `true` and
`false` as words, a string as itself, a number as its digits, and JSON indented by 2.
`default-value.test.ts` covers the four types.

### 4. Delete

On `Flags/Show.tsx`, the heading row gets an "Edit" outline button and a "Delete"
button. Delete opens a Catalyst `Dialog`:

- Title: "Delete `<key>`?" Description: "Apps that read this flag will get no value
  for it. This can't be undone."
- Actions: "Cancel" and a red "Delete flag", which calls
  `router.delete(`/flags/${key}`)`.

### 5. Tests

In `tests/flags.rs`:

| Test                                  | Checks                                                              |
|---------------------------------------|---------------------------------------------------------------------|
| A guest is sent to sign in            | `GET /flags/{key}/edit` redirects to `/login`                       |
| The edit form renders                 | `Flags/Edit` with the flag                                          |
| An update saves                       | New description and default value, redirect to `/flags/{key}`       |
| An empty description clears it        | `description` becomes `NULL`                                        |
| The stored type decides the value     | `abc` for a number flag fails on `default_value`, value unchanged   |
| Key and type can't change             | Sending `key` and `value_type` leaves both as they were              |
| Delete removes the flag               | `DELETE` redirects to `/flags`, the row is gone                     |
| Unknown keys are 404s                 | Edit, update and delete of `nope`                                   |

### 6. Browser check

Edit `max-upload-mb` to `50` with a new description, then a json flag, then try a bad
value. Delete `rate-limit` through the dialog, and cancel once first.

## Risks

- **`ValidatesRequest` with a fill struct.** CQR-206 used `#[validate(authenticated)]`.
  Here the trait carries `authorize` and `rules`. If the two can't combine, fall back to
  the handler's `invalid!` check alone.

## As-built notes

Recorded 2026-12-05.

1. **Built as planned.** `ValidatesRequest` with `request.model("flag")` combines with
   the fill struct, so the edit form checks the default value against the stored type
   during validation. The handler's `invalid!` stays as the fallback. `authorize`
   returns `request.authenticated().await` directly, after a `clippy` hint.
2. **Key and type are disabled fields.** They show in the form but aren't submitted,
   and `EditFlag` has no field for them, so a hand-made request can't change them
   either.
3. **The console only shows dev server restarts.** Its errors are all
   `ERR_CONNECTION_REFUSED` and `ERR_CONNECTION_RESET` from the restarts after Rust
   changes. The pages log nothing.
