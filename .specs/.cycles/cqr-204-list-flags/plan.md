# Plan: The flags list

CQR-204. Planned 2026-12-05. The brief and its decision are in
[`request.md`](./request.md).

**Size:** small, about 2 hours. The first page after the dashboard, the first
paginated query and the first real move of the sidebar's current-item bar.

## What changes

| Area                        | Today                              | After this cycle                                               |
|-----------------------------|------------------------------------|----------------------------------------------------------------|
| Routes, `src/routes/web.rs` | `/`, `/dashboard`, sign in and out | Plus `GET /flags`, behind `Authenticate`                       |
| Handlers                    | `dashboard`, `session`             | Plus `flags::index`                                            |
| Seeders                     | `database`: the test user          | Plus `flags`: one example flag per type, called by `database` |
| Frontend                    | `Dashboard`, `Auth/Login`, `Error` | Plus `Flags/Index`, `FlagTypeBadge`, `Paginator` and `EmptyState` |
| Feature tests               | 29                                 | Plus the list rows in `tests/flags.rs`                         |

## Approach

### 1. Example flags for local development

A `flags` seeder in `database/seeders/mod.rs`, called from `database`, creates four
flags with readable keys, one per type: `checkout-redesign` (boolean, `false`),
`welcome-message` (string), `max-upload-mb` (number, `25`) and `pricing-config`
(json). `laravel db:seed flags` adds them to an existing database without touching the
test user.

### 2. The handler and route

```rust
// src/http/handlers/flags.rs
pub async fn index() -> laravel::Result<Page> {
    let flags = Flag::query().order_by(Flag::key.asc()).paginate(50).await?;

    Ok(inertia::render("Flags/Index", props! { flags }))
}
```

- The paginator reads `?page=` from the request and serializes as `data` plus the
  metadata in `pagination.md`: `current_page`, `last_page`, `total`, `links` and the
  rest.
- `GET /flags` goes in the `Authenticate` group in `web.rs`, so guests go to `/login`.

### 3. The page

`resources/js/pages/Flags/Index.tsx`, attached as `Index.layout = AppLayout`:

- `<Head title="Flags" />`, then a row with `Heading` "Flags" and a `Button` "Create
  flag" to `/flags/create`, which 404s until CQR-206.
- No flags: an `EmptyState` with the outline flag icon, "No flags yet" and "Create a
  flag to control a feature without a deploy." The dashboard's empty state becomes the
  same component, so the markup lives in one place.
- Flags: a Catalyst `Table` with Key (monospace), Type (`FlagTypeBadge`), Default value
  (`JSON.stringify`, so strings show their quotes, in monospace, truncated) and Updated
  (a date).
- `Paginator` under the table when there is more than one page.

New shared pieces:

- `resources/js/types/index.ts`: `ValueType`, `Flag` and `Paginator<T>`.
- `resources/js/components/flag-type-badge.tsx`: a `Badge` per type. CQR-205's page uses
  it too.
- `resources/js/components/paginator.tsx`: maps a paginator's `links` to the kit's
  `Pagination`, `PaginationPrevious`, `PaginationList`, `PaginationPage`, `PaginationGap`
  and `PaginationNext`. Hrefs are `?page=n`, built from each link's `page`, since the
  paginator's URLs are absolute and the kit's links are for app URLs.
- `resources/js/components/empty-state.tsx`: icon, title, text and an action.

### 4. Tests

In `tests/flags.rs`:

| Test                                 | Checks                                                                 |
|--------------------------------------|------------------------------------------------------------------------|
| A guest is sent to sign in           | `GET /flags` redirects to `/login`                                     |
| Flags are listed by key              | Three flags created out of order come back as `flags.data` sorted by key |
| The list pages at 50                 | 51 flags: page 1 has 50, `last_page` is 2, page 2 has 1                |
| An empty list                        | `flags.data` is empty and `flags.total` is 0                           |

### 5. Browser check

With the dev server and the seeded flags, signed in as `test@example.com`:

- Dashboard to Flags through the sidebar. The current-item bar slides from Dashboard to
  Flags with no console errors. This closes the `motion` 15 risk, or the fallback is
  `motion@^12`.
- The four seeded flags, sorted by key, with their badges and values.
- 375 px, and light and dark.

## Risks

- **`motion` 15** is the roadmap's open risk. If the bar jumps or errors, pin
  `motion@^12` and record it.
- **Paginator hrefs.** `?page=n` relies on the kit's `link.tsx` accepting queries as app
  URLs, which `isAppHref` does.

## As-built notes

Recorded 2026-12-05.

1. **`props!` comes from `laravel::inertia`.** The prelude doesn't export it, so the
   handler imports `laravel::inertia::{self, Page, props}`.
2. **`motion` 15 animates the sidebar.** Clicking Dashboard from Flags moved the
   current-item bar from 131 px to 93 px over about 520 ms, through a `translate`
   transform, with no console errors. The roadmap's `motion` risk is closed, and no
   fallback to `motion@^12` is needed.
3. **The dashboard still says "No flags yet".** The CQR-202 placeholder doesn't read
   the flags, so it shows its empty state even with four flags. It now uses
   `EmptyState`, unchanged in wording. Recorded as a known gap.
4. **The paginator is checked by tests only.** The four seeded flags fit one page, so
   the browser never drew `Paginator`. The `?page=2` test covers the server side.
5. **Narrow screens.** At 375 px the table scrolls sideways inside its own container,
   as Catalyst tables do, and the page itself doesn't.
6. **The list is newest update first, not by key.** Changed on request after review,
   2026-12-05, replacing the ticket's decision 1. `flags::index` orders by
   `updated_at` descending, then `id` descending, so flags saved in the same instant
   still page in a stable order. The "listed by key" test became two: newest update
   first, and newest created first on a tie.
