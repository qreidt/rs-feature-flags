# Plan: Search flags and list the ones with drafts

CQR-265. Planned 2026-12-16. The brief is in [`request.md`](./request.md), the design in
the [redesign plan](../../features/admin-ui/redesign.md).

**Size:** medium. `flags::index`, its page, and the shared paginator.

## Approach

### 1. Paging keeps the filters

`components/paginator.tsx` links to a bare `?page=N`, which drops every other filter: page
2 of `/audit-log?user=3` lists everyone's events. The server's own links do carry the
filter, through `appends(&filter)`. They are absolute, so `pageHref(url)` in
`lib/paginator.ts` takes their query, and the paginator links by that.

### 2. The handler

- `FlagFilter` gains `search`, at most 64 characters like a key, and `status`, where only
  `draft` means anything. Both are optional, so a bad value is dropped, as the framework
  does for `#[laravel::query]`.
- A scope, `FlagFilter::matching`, applies the search and the project. The list and both
  counts start from it. The list adds `has_where(Flag::revisions, status = draft)` when
  asked.
- `contains` escapes `%` and `_`, and matches in any case.
- The live rows load with `with_count(FlagEnvironment::targeting_rules)`.
- The page gets `counts: { all, drafts }`.

### 3. The page

- `activeRules(flag)` in `lib/flag-environments.ts` sums `targeting_rules_count` over the
  rows that are on.
- `components/link-tabs.tsx` draws tabs that are links, with an optional count. The flag
  page reuses it in CQR-266.
- The search field waits 300 ms, then visits with `replace` and `preserveState`, so the
  field keeps its focus and Back leaves the list.
- The tabs, the search and the project select each keep the other two filters, through one
  `flagsHref(filter)`.
- With no flags at all, the page shows only "No flags yet". An empty Drafts tab says "No open
  drafts". Any other search with no result says "No flags match".
- `environments` leaves the props, since no column needs it.

## Tests

| File                             | Test                                                         |
|----------------------------------|--------------------------------------------------------------|
| `lib/paginator.test.ts`          | A page URL keeps its other parameters                        |
| `lib/flag-environments.test.ts`  | `activeRules`: rows not loaded, none, on, off, and both      |
| `lib/flag-filter.test.ts`        | `flagsHref` for no filter, one, all three, and a blank search |
| `tests/flags.rs`                 | The search matches any part of the key, in any case, and takes `%` and `_` literally |
| `tests/flags.rs`                 | `status=draft` lists a flag until its draft is published or discarded |
| `tests/flags.rs`                 | The three filters combine, page 2 keeps them, and both counts respect the search and project |
| `tests/flags.rs`                 | The live rows carry their rule counts, without a draft's     |

## Risks

- **Focus while typing.** A visit that remounts the page would take the focus out of the
  search field. The browser check types a whole word.
