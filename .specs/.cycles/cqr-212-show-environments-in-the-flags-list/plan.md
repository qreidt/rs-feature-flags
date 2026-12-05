# Plan: Show each flag's environments in the flags list

CQR-212. Planned 2026-12-05. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small, about 1.5 hours. CQR-211 made the data. This cycle reads it in the list.

## What changes

| Area             | Today                                  | After this cycle                                          |
|------------------|----------------------------------------|-----------------------------------------------------------|
| `flags::index`   | A page of 50 flags                     | The same page with each flag's `flag_environments`, plus every environment |
| `Flags/Index.tsx`| Key, type, default value, updated      | Plus an Environments column of badges                     |
| Feature tests    | 85                                     | Plus the list test in `tests/flags.rs`                    |

## Approach

### 1. The handler

```rust
pub async fn index() -> laravel::Result<Page> {
    let flags = Flag::query()
        .with(Flag::flag_environments)
        .order_by(Flag::updated_at.desc())
        .order_by(Flag::id.desc())
        .paginate(50)
        .await?;
    let environments = Environment::query().order_by(Environment::id.asc()).get().await?;

    Ok(inertia::render("Flags/Index", props! { flags, environments }))
}
```

- `with` runs one query for the rows of the whole page, so the list makes three
  queries whatever the page size: flags, their rows, environments (plus the count for
  the paginator).
- The framework never lazy-loads, and leaves an unloaded relationship out of the JSON.
  So `flag_environments` on every flag in the props, even as an empty list, shows the
  eager load ran. The test checks that.

### 2. The column

In `Flags/Index.tsx`, after Type: an Environments header, and per row a
`flex flex-wrap gap-1` of `Badge`s, one per environment in the order given. A badge is
`green` when the flag has an `enabled` row for that environment, `zinc` otherwise,
and shows the key either way. The state also goes into the badge's text for screen
readers, with an `sr-only` "on" or "off", since color alone doesn't carry it.

With no environments the column has nothing to show, so it's left out of the table.

### 3. Tests

In `tests/flags.rs`:

| Test                                           | Checks                                                     |
|------------------------------------------------|------------------------------------------------------------|
| The list carries each flag's environment states | `environments` oldest first. A flag on in `development` and off in `staging` has both rows with those values. A flag with no rows has an empty `flag_environments`, which proves the eager load |

### 4. Browser check

After `laravel migrate:fresh --seed`, signed in as `test@example.com`:

- `/flags`: `checkout-redesign` has a green `development` badge and zinc `staging` and
  `production`. The other flags are all zinc.
- Turn a flag on in `production` on its page, go back, and see the green badge.
- Light and dark mode.

## Risks

- **`with` before `paginate`.** The docs show `with` on `get`. If paginate drops it,
  call `.load(..)` on the page's items instead.

## As-built notes

1. **A shared helper for the on check.** The badges needed the same "which environments
   is this flag on in" set as CQR-211's switches. Rather than a second copy, it is
   `enabledEnvironmentIds` in `resources/js/lib/flag-environments.ts`, used by both
   pages. A missing row and an off row both read as off. Its unit test has 5 rows,
   bringing `npm test` to 29.
2. **Back shows the list from history.** Inertia restores a page's props from browser
   history on Back without asking the server. So after turning a flag on from its
   page, Back to `/flags` shows the badges as they were until the next visit. The
   flag page's back link and the sidebar both make a fresh visit and show the new
   state. This is how every Inertia page here behaves, so it goes in the known gaps
   rather than into a fix for one page.
