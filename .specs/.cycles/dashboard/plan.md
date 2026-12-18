# Plan: Build the dashboard

Planned 2026-12-17, with no Linear issue yet. The brief is in [`request.md`](./request.md).
The design and its decisions are in the [dashboard plan](../../features/admin-ui/dashboard.md),
and this file says how to build them, step by step.

**Size:** large. Backend and frontend, in two stages of seven steps, D1 to D7.

## What changes

| Area              | Today                                             | After this cycle                                    |
|-------------------|---------------------------------------------------|-----------------------------------------------------|
| `/dashboard`      | "No flags yet" for everyone, whatever exists      | One environment's cards, tiles, flags, readers and, for admins, webhooks |
| `dashboard::show` | Renders `Dashboard` with no props                 | Reads `?environment`, `?differs` and `?page`, and loads the props below |
| Usage             | Nothing records who reads what                    | `reader_usage` by hour, `last_used_at`, and `open_streams` per process |
| Background work   | `watch-sdk-payloads` every second, `inspire` hourly | Also `flush-reader-usage` and `record-open-streams` every 10 seconds, and a daily prune |

## Approach

### 1. Readings and the flags table (D1)

`dashboard::show` takes `Query<DashboardQuery>`, with `environment` and `differs` as optional
strings, serialized back for the paginator's links as `FlagFilter` is. The page number comes
from `pagination::current_page()`.

It loads, with `task::try_join!`:

- the environments, by id
- every flag with its project and its live revision's `flag_environments` and rules, newest
  update first as on `/flags`
- the ids of the flags with an open draft

The selected environment is the one whose key matches, else the first protected one, else
the first.

Each flag gets one `State` per environment from its live row, worked out in Rust:

| Live row                                         | `State`                      | Reach         |
|--------------------------------------------------|------------------------------|---------------|
| None, or off                                     | `Off`                        | Off           |
| On, with rules whose rollout is below 100        | `Rollout { percent, count }`, `percent` from the first such rule by position | that percent |
| On, with other rules                             | `Rules { count }`            | On            |
| On, with no rules                                | `Default`                    | On            |

Reach is what Elsewhere compares. A flag's `elsewhere` groups the other environments whose
reach differs from the selected one's, in environment order. An empty list means the flag
reads the same everywhere, and `?differs=1` keeps the flags with a non-empty one. The server
owns that comparison, so the filter and the column can't disagree.

The handler filters in memory, then builds one page of 50 with `Paginator::new(rows, total, 50,
page)` and `.appends(&query)`. Each row holds the key, the type, the project, `draft_open`,
the selected environment's `state` and `elsewhere`.

Each environment in the props has its key, description, `protected`, `flags_on`, the flags
not `Off` there, and `partial`, the flags with a `Rollout` there. Both come from the same
states.

The page:

- `components/environment-cards.tsx` renders one Inertia `Link` per environment, with
  `aria-current="page"` on the selected one. A card keeps `?differs` and drops `?page`.
- The flags card has a Switch for "Only flags that differ", which visits the same URL with or
  without `differs=1`, keeping the scroll. Each key links to `/flags/{key}`.
- `lib/dashboard.ts` writes the text. `stateText` gives Off, "10% rollout", "2 rollouts",
  "3 rules" or "Default value". `elsewhereText` gives one phrase per group, as in "On in
  development and staging", joined with "; ", or "Same everywhere".
- No environments shows an empty state with a link to Environments, and Create environment
  when `auth.can.manage_environments`. No flags keeps today's empty state.
- Below `md` the table scrolls sideways inside its card.

### 2. Tiles (D2)

- **Flags on** reads `flags_on` and `partial` from the selected environment.
- **Open drafts** loads the drafts with their flag and creator, and calls
  `revisions::review(flag, draft)` on each. It keeps the drafts whose `reaching` has the
  environment. The props carry the count and the first two, with flag key and creator. The
  caption says it needs an admin when the environment is protected.
- **Last publish** loads the 20 newest published revisions by `published_at`, with flag and
  publisher. It calls `review` on each in turn and stops at the first whose `reaching` has the
  environment. `review` compares a revision with the one published before it, so this works
  for any published revision. None found reads "Not in the last 20 publishes".
- **Readers** counts the environment's connections and keys.

The loads run together with `task::try_join!`. The four tiles sit in a grid of four that wraps
to two, then one.

### 3. Who reads it (D3)

The environment's `SdkConnection` and `ApiKey` rows, each with its project, by name. Each
reader in the props has `kind`, `id`, `name`, an API key's `prefix`, its `project` and
`created_at`. A connection links to `/sdk-connections/{id}`, a key to `/api-keys`. With
neither, the card says so, with a link to create a connection when
`auth.can.manage_sdk_connections`.

### 4. Webhooks (D4)

- The handler asks `WebhookPolicy::view_any`. For anyone else it leaves the `webhooks` key out
  of the props.
- It loads every webhook and each one's newest delivery. Webhooks are few, so the cards'
  Failing chips can come from the same load. The card lists the webhooks whose
  `environment_id` is the environment or null.
- `retry_after` in `src/jobs/deliver_webhook.rs` becomes `pub`.
- A webhook's status is `Disabled` when its switch is off, `NoDeliveries` when it has none,
  and `Healthy` when its newest delivery has a 2xx and no error. Otherwise `retry_after` of the
  newest attempt gives `Failing { next_retry_at }`, or `None` gives `GaveUp`.
- The last 24 hours come from that webhook's deliveries in the window, grouped by
  `event_id`. Sent is the number of events, and delivered is the events whose newest attempt
  succeeded.
- An environment card shows Failing to admins when an enabled webhook that hears it is Failing
  or GaveUp.

### 5. Counting requests (D5)

Two migrations:

- `create_reader_usage_table` has `sdk_connection_id` and `api_key_id`, both nullable and
  cascading on delete, with a check that exactly one is set. Then `hour` as a timestamp,
  `requests` and `unchanged` as bigints, a unique index on each reader column with `hour`, and
  an index on `hour` for the prune. PostgreSQL lets nulls repeat in a unique index, so each
  index only ever matches its own kind of reader.
- `add_last_used_at_to_readers` adds a nullable `last_used_at` to `sdk_connections` and
  `api_keys`.

`ReaderUsage` is the model, with its factory, in `src/models/reader_usage.rs`.
`src/actions/reader_usage.rs` holds the rest:

- `Reader`, a connection id or a key id.
- `UsageCounts`, a singleton holding a map of reader and hour to requests and 304s, and the
  newest time each reader was seen.
- `flush`, which swaps the map out. It upserts each row with
  `requests = reader_usage.requests + excluded.requests`, as the queries guide's upsert shows,
  and moves `last_used_at` to the newer of the two times.
- `prune`, which deletes rows whose hour is over 30 days old.

The payload and evaluation handlers name their reader with `context::add_hidden`. The
`count_reader_usage` middleware in `src/http/middleware/` runs `next`, then reads the reader
back with `context::get_hidden` and records it with the response's status. A request that
named no reader, like an unknown key, records nothing.

In `src/routes/api.rs` the payload route takes `(count_reader_usage, CacheHeaders…)`, in that
order, so the counter sees the 304. The evaluation route takes `count_reader_usage` inside the
`Authenticate` group, so a 401 never reaches it.

In `src/app.rs` the `flush-reader-usage` tick runs every 10 seconds, on servers only, with
`run_on_shutdown()`. In `src/console/mod.rs`, `schedule.call(reader_usage::prune).daily()`.

### 6. Counting streams (D6)

- `create_open_streams_table` has `process`, `sdk_connection_id`, cascading on delete,
  `streams` and `updated_at`, unique on the process and the connection.
- `PayloadWatch` gains `process`, a random id chosen when the singleton starts, and a count per
  connection behind a mutex. `open(connection_id)` raises the count and returns a guard that
  lowers it on drop.
- `sdk_streams::show` holds that guard for the life of the stream. Dropping the stream's
  future drops the guard, so a client that goes away lowers the count too.
- `record-open-streams` runs every 10 seconds, on servers only. It upserts a row per
  connection with streams open, and deletes this process's rows for the others.
- The daily task also deletes `open_streams` rows not updated for a day.

### 7. Traffic on the dashboard (D7)

- Per environment, the props gain `requests_24h` and `health`. `health` is Failing for admins
  when a webhook fails, Quiet when it has readers and none made a request in 24 hours, No
  readers when it has none, and Healthy otherwise.
- For the selected environment, `hourly` holds 24 points, each with the hour's start in UTC,
  `requests` and `unchanged`, with 0 for empty hours. `streams_open` sums the
  `open_streams` rows of its connections updated in the last 30 seconds.
- Each reader gains `requests_24h` and `last_used_at`. A reader with no `last_used_at`, or one
  older than 7 days, gets the amber mark.
- Payload requests and Streams open replace Last publish and Readers. Payload requests shows
  the share answered 304.
- `components/hourly-chart.tsx` draws the 24 points in plain SVG. It has a 2px line, a hairline
  grid, and a crosshair and tooltip on pointer and keyboard focus. Its text summary names the
  busiest hour, and its 24 hours are also in a visually hidden table. The hours read in the
  browser's time zone through `Intl.DateTimeFormat`. The busiest hour and the labels are pure
  functions in `lib/hourly-chart.ts`.

## Tests

| File                         | Step | Test |
|------------------------------|------|------|
| `tests/dashboard.rs`         | D1   | The default environment, an unknown key, and each card's `flags_on` and `partial` |
| `tests/dashboard.rs`         | D1   | Each `State`, from factory rows and rules, and Draft open |
| `tests/dashboard.rs`         | D1   | `elsewhere` groups, and `?differs=1` over 60 flags keeping its count and links on page 2 |
| `tests/dashboard.rs`         | D2   | Open drafts counting only where a draft reaches, and a new default value wherever the flag is on |
| `tests/dashboard.rs`         | D2   | Last publish skipping a newer publish that reached another environment |
| `tests/dashboard.rs`         | D3   | Readers of this environment only, with their projects |
| `tests/dashboard.rs`         | D4   | No `webhooks` key for a viewer and an editor, each status from factory deliveries, the 24-hour counts, another environment's webhook left out, and the card's Failing chip |
| `tests/sdk_payloads.rs`      | D5   | A request and a 304 counted after `app.tick("flush-reader-usage")`, `last_used_at` moved, nothing for an unknown key, and the prune |
| `tests/api_evaluations.rs`   | D5   | An evaluation counted against its key, and nothing for a 401 |
| `tests/sdk_streams.rs`       | D6   | The count rising and falling with a stream, rows from two processes adding up, and a stale row ignored |
| `tests/dashboard.rs`         | D7   | `hourly` against `reader_usage` rows, `streams_open`, each `health`, and each reader's `last_used_at` |
| `lib/dashboard.test.ts`      | D1   | `stateText` and `elsewhereText` rows |
| `lib/hourly-chart.test.ts`   | D7   | The busiest hour and the local hour labels |

## Risks

- **In-memory paging loads every flag's live rows.** That's fine at hundreds of flags. At
  thousands, the states want a grouped query of their own.
- **`review` per open draft, and up to 20 for Last publish.** Cheap while drafts and publishes
  are few. If not, the reached environments can be stored on the revision when it's
  published.
- **A dropped stream must drop its guard.** If the framework keeps the stream's future alive
  after a disconnect, the counts drift up. The D6 test closes a stream and checks the count.
- **Ticks don't run in tests.** Each tick test calls `app.tick` by name.
- **No deploy in the specs runs `schedule:run`.** The prune then never runs, and the tables
  grow. The numbers stay right, since every read filters by time.

## Order

D1, D2, D3 and D4 build stage 1, and the dashboard works after each. D5 and D6 don't touch
the page, so they can go in either order. D7 needs all six.
