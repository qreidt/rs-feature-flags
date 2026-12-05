# Plan: The flag page

CQR-205. Planned 2026-12-05. The brief and its decision are in
[`request.md`](./request.md).

**Size:** small, about 1.5 hours. The first route with a model in the URL.

## What changes

| Area                        | Today                         | After this cycle                                         |
|-----------------------------|-------------------------------|----------------------------------------------------------|
| `Flag` model                | Bound by `id`                 | `#[model(route_key = "key")]`, so routes bind it by key  |
| Routes, `src/routes/web.rs` | `GET /flags`                  | Plus `GET /flags/{flag}`, behind `Authenticate`          |
| Handlers                    | `flags::index`                | Plus `flags::show`                                       |
| Frontend                    | `Flags/Index`                 | Plus `Flags/Show`. List rows link to it                  |
| Feature tests               | 33                            | Plus the show rows in `tests/flags.rs`                   |

## Approach

### 1. Bind flags by key

`route_key = "key"` on `#[model]`, from `models.md`'s route model binding. The route
parameter is `{flag}`, matching the struct name, and the handler takes the model:

```rust
// src/routes/web.rs, in the Authenticate group
route.get("/flags/{flag}", flags::show);

// src/http/handlers/flags.rs
pub async fn show(flag: Flag) -> Page {
    inertia::render("Flags/Show", props! { flag })
}
```

An unknown key never reaches the handler: binding answers 404. `redirect!(flags::show,
&flag)` will build `/flags/<key>` for CQR-206 and CQR-207.

### 2. The page

`resources/js/pages/Flags/Show.tsx`, attached as `Show.layout = AppLayout`:

- `<Head title={flag.key} />`.
- A back link to `/flags`, "Flags" with a chevron, as in the kit demo's detail pages.
- A heading row with the key in monospace and `FlagTypeBadge`.
- A `DescriptionList`: Description (or "No description" in zinc), Type, Default value,
  Created and Updated. The default value is in monospace. A json value is
  `JSON.stringify(value, null, 2)` in a `<pre>`, and other types are
  `JSON.stringify(value)`, so a string shows its quotes, as in the list.
- Dates as a medium date and short time.

### 3. List rows link to the page

`TableRow href={`/flags/${flag.key}`}` in `Flags/Index.tsx`, with `title` set to the
key for the row's accessible name. Catalyst rows with `href` are whole-row links.

### 4. Tests

In `tests/flags.rs`:

| Test                       | Checks                                                       |
|----------------------------|--------------------------------------------------------------|
| A guest is sent to sign in | `GET /flags/{key}` redirects to `/login`                     |
| The flag page renders      | `Flags/Show` with `flag.key`, `flag.value_type` and `flag.default_value` |
| An unknown key is a 404    | `GET /flags/nope` returns 404                                |
| The id doesn't bind        | `GET /flags/{id}` returns 404, since binding uses the key    |

### 5. Browser check

From the list, click each seeded flag. Check the description list, the pretty-printed
JSON for `pricing-config`, the back link, and light and dark.

## Risks

- **`route_key` and the `id` column.** The binding must use `key`. The id test row
  catches a binding that still uses `id`.

## As-built notes

Recorded 2026-12-05.

1. **Built as planned.** `route_key = "key"` binds `{flag}` by key, so an unknown key
   and a numeric id both 404 before the handler runs.
2. **The dev server restarts on Rust changes,** and the local `.env` keeps sessions in
   memory, so the browser check signed in again. The console's `ERR_CONNECTION_REFUSED`
   lines come from that restart window, not from the pages.
