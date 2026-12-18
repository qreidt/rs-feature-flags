# Dashboard

**Implemented**, 2026-12-17, in the cycle [`dashboard`](../../.cycles/dashboard/) on
`feat/dashboard`, in review as PR #71. No tickets exist yet. The [as-built notes](#as-built-notes) at the end say
where the build differs from this plan.

The design is board E, "One environment in depth", on the
[Dashboard alternatives](https://claude.ai/artifact/WJhbemALDMaNY988MxXG1X) canvas, read at
version `1797538375-7a7b`. The canvas keeps boards A to G, so the other directions stay there
to compare. E replaces the placeholder at `/dashboard`, which says "No flags yet" even when
flags exist (CQR-204, as-built note 3).

E answers one question. How is this environment doing, and what is live in it? Three cards
at the top pick the environment. Under them sit four tiles, the environment's flags and how
each differs elsewhere, its traffic, the apps and backends that read it, and its webhooks.

## Scope

Two stages in a Dashboard milestone, which doesn't exist in Linear yet. It would come after
Redesign and before Later · Experimentation. Stage 1 draws E from data the app already
stores. Stage 2 adds usage tracking, N1 on the canvas, and fills in the traffic. The dashboard
works after every step, so the work can stop at any of them. D1 to D7 are placeholders until
the tickets exist.

| Step | Goal                                   | Needs    | Size   | Backend |
|------|----------------------------------------|----------|--------|---------|
| D1   | Pick an environment and list its flags |          | large  | `dashboard::show` reads `?environment`, `?differs` and `?page` |
| D2   | Add the summary tiles                  | D1       | medium | open drafts and the last publish per environment |
| D3   | List who reads the environment         | D1       | small  | connections and keys by environment |
| D4   | Show the environment's webhooks        | D1       | medium | each webhook's latest delivery, for admins |
| D5   | Count requests per reader              |          | large  | a `reader_usage` table, `last_used_at`, a middleware and a tick |
| D6   | Count open streams                     | D5       | medium | an `open_streams` table that the watch tick keeps |
| D7   | Show traffic on the dashboard          | D2 to D6 | medium | hourly counts and stream totals in the props |

Stage 1 is D1 to D4. Stage 2 is D5 to D7. D5 and D6 don't touch the dashboard's page, so they
can start beside stage 1.

N2 evaluation counts, N3 flag lifecycle and N4 publish receipts stay on the canvas as ideas
for boards D, A and G. None of them is planned.

### What each stage shows

| Part of E          | Stage 1                                           | Stage 2 |
|--------------------|---------------------------------------------------|---------|
| Environment cards  | key, Protected badge, flags on                    | requests in 24 hours and a health chip |
| Flags on tile      | as drawn, with partial rollouts under the count   | the same |
| Second tile        | Last publish                                      | Payload requests, with the hourly line and the share answered 304 |
| Third tile         | Readers, the count of SDK connections and API keys | Streams open |
| Open drafts tile   | as drawn                                          | the same |
| Flags table        | as drawn, with the Elsewhere column               | the same |
| Requests per hour  | not shown                                         | as drawn |
| Who reads it       | name, kind, project and created date              | requests in 24 hours and the last request |
| Webhooks           | as drawn, for admins only                         | the same |

## Decisions

### The environment is in the URL

- **`/dashboard?environment=production` picks the environment.** Each card is a link, Back
  works, and the handler loads one environment's details. The flag page's tabs work the same
  way since CQR-266.
- **Without `?environment`, the dashboard opens the first protected environment**, else the
  first by id. In the seed that's `production`, which the canvas opens first. An unknown key
  falls back to the same default, so an old link to a deleted environment still opens a page.
- **The cards stay cards.** Each is a link with `aria-current="page"` on the selected one, not
  the kit's text tabs, so it can carry its counts.

### Live, not draft

- **Every count reads the live revision**, as payloads and the flag list do. A draft shows only
  as a "Draft open" mark in the table and in the Open drafts tile.
- **A flag is on in an environment when its live `flag_environments` row is enabled.**

### The flags table

- **The State column says what the environment serves.** Off when the switch is off. "N%
  rollout" when a live rule there has a rollout below 100, from the first such rule by
  position, or "N rollouts" when there are several. Otherwise "N rules", or "Default value"
  when there are none.
- **Elsewhere compares the switch and the rollout, not the rules.** Each other environment
  reads as Off, On or its rollout percentage, and environments that read the same are
  grouped, as in "On in development and staging" or "10% in staging". A flag that reads the
  same everywhere says "Same everywhere". Environments often have different rules on purpose,
  such as a beta group in staging only, so counting rules as drift would mark nearly every
  flag.
- **"Only flags that differ" is `?differs=1`.** The server filters, so the paging and the count
  stay right.
- **50 flags a page, newest update first**, as on `/flags`, with the same paginator. Each key
  links to its flag page.
- **No project filter yet.** E doesn't draw one. A `?project=` like the flag list's can come
  later.

### Tiles

- **Flags on** counts the environment's enabled flags out of all flags, with a meter and "N in
  a partial rollout" under the count.
- **Open drafts** counts the open drafts whose changes reach this environment.
  `revisions::review` already works that out as `reaching`, and a new default value reaches
  every environment where the flag is on. With one draft, the caption names the flag and who
  opened it, and says it needs an admin when it reaches a protected environment. With more,
  it names the first two and links to `/flags?status=draft`.
- **Last publish**, in stage 1, says when the latest publish that reached this environment went
  live, for which flag and by whom. It walks the last 20 published revisions, newest first,
  diffs each against `revisions::base_of`, and stops at the first whose `revisions::reached`
  holds the environment. Past 20 it says "Not in the last 20 publishes".
- **Readers**, in stage 1, counts the environment's SDK connections and API keys.
- **Stage 2 swaps Last publish and Readers for Payload requests and Streams open**, which gives
  E's four tiles as drawn.

### Who reads it

- **Readers are the environment's SDK connections and API keys**, connections first. Each
  shows its name, its kind, an API key's prefix and a project badge when it's limited to one.
  A connection links to its page. A key links to the API keys list, since keys have no page of
  their own. Every role can list both today, so every role sees this card.
- **Stage 2 adds requests in the last 24 hours and the last request.** A reader with no request
  in 7 days, or none ever, gets the amber mark the canvas draws.

### Webhooks

- **Only admins get the Webhooks card**, because `WebhookPolicy::view_any` allows admins only.
  The handler leaves webhooks out of other roles' props instead of hiding them on the page.
- **The card lists the webhooks that hear this environment**, the ones set to it and the ones
  set to all environments.
- **A webhook's status comes from its latest delivery.** Healthy after a 2xx. Failing when the
  latest attempt failed, with "Next retry in N minutes" from `DeliverWebhook`'s schedule, or
  "Gave up after 5 attempts". Disabled when its switch is off. "No deliveries yet" when it has
  none.
- **The detail line counts the last 24 hours**, as the events whose last attempt succeeded out
  of the events sent.

### Stage 2: usage tracking

- **What counts.** Each `GET /api/sdk/{client_key}` counts against its connection, with 304s
  counted apart. Each `POST /api/evaluations` counts against its API key. A request with an
  unknown key or a bad secret counts nowhere. The stream URL doesn't count as a request. Its
  events make the SDK fetch the payload URL, and that fetch counts.
- **Where it counts.** A middleware on those two routes, listed before `CacheHeaders` on the
  payload route. Route middleware see the response in reverse order, so it sees the final
  status, 304s included. The handler names the reader that answered for it. A rejected API key
  stops at `Authenticate`, which runs before route middleware, so it never reaches the count.
- **Storage.** A `reader_usage` table with `sdk_connection_id` or `api_key_id`, exactly one of
  them, both foreign keys that cascade on delete. Then `hour`, `requests` and `unchanged`,
  unique on the reader and the hour. `sdk_connections` and `api_keys` each gain
  `last_used_at`.
- **No write per request.** Each server process adds up its counts in memory. A
  `flush-reader-usage` tick writes them every 10 seconds, as upserts that add to the hour's
  row, and moves `last_used_at` forward. With `run_on_shutdown()` it flushes once more when the
  server stops, so only a crash loses counts, at most 10 seconds of them. The dashboard reads
  the table, so it sees every process's counts.
- **30 days of hours.** A daily task in `src/console/mod.rs`, beside the hourly `inspire`,
  deletes older rows. E needs only the last 24 hours, and a month leaves room for a week view
  or board D later.
- **Open streams.** A process's `PayloadWatch` knows how many streams it holds, but not for
  which connection. It gains a count per connection, which a stream raises when it opens and
  lowers when it's dropped. A `record-open-streams` tick upserts one `open_streams` row per
  process and connection every 10 seconds, with the count and the time, and deletes the rows
  whose count went to 0. A process names itself with a random id when it starts. The dashboard
  sums the rows updated in the last 30 seconds, so a dead process's rows stop counting, and the
  daily task deletes them.
- **The health chip.** Failing, for admins, when a webhook that hears the environment is
  failing. Quiet when it has readers and none made a request in 24 hours. No readers when it
  has none. Healthy otherwise. Stage 1 shows the Protected badge, and Failing to admins.
- **Hours are in the viewer's time zone.** The server sends each hour's start in UTC, and the
  page labels the axis and the tooltip in local time.

### Two changes to the canvas

- **"Default value", not "On for everyone".** An environment that's on with no rules serves the
  flag's default value, which may well be `false`. The flag page already says "Everyone gets
  the default value".
- **One line color.** The canvas gives each environment its own color, a dash on its card and
  the line in the chart. The chart only ever shows one environment, so it draws one blue line
  and the cards drop the dash. The app keeps its zinc look.

### What the canvas doesn't draw

- **No environments.** An empty state with a link to Environments, and Create environment for
  admins.
- **No flags.** The flags card keeps today's empty state, "No flags yet", with Create flag for
  editors and admins.
- **Roles.** Viewers and editors see everything but the Webhooks card. Create flag shows only
  when `auth.can` allows it.
- **Phone width.** The cards stack, the tiles go two across and then one, and the table scrolls
  sideways inside its card, as the lists do since CQR-264.
- **A screen reader's chart.** The chart has a text summary, and its 24 hours as a visually
  hidden table.

## Steps

Every step also has to meet these, so they aren't repeated below:

- Checked in the built-in browser at 375 px and 1280 px, light and dark, as a viewer, an
  editor and an admin.
- All seven gates pass.
- The specs are updated to as-built.

### D1. Pick an environment and list its flags

**Goal.** The dashboard shows real flags, one environment at a time.

- `dashboard::show` takes a query struct with `environment`, `differs` and `page`. It loads
  the environments by id, picks one as decided above, and loads 50 flags with their live
  revision's `flag_environments` and rules, as `flags::index` loads its counts.
- The props give each environment its key, protected flag and flags-on count, and each flag
  its key, type, project, whether a draft is open, and one reading per environment, made of
  the switch, the rule count and the rollout. The page writes the State and Elsewhere text
  from those, so its wording has unit tests.
- `?differs=1` needs the readings on the server too. The handler works them out for every
  flag and pages the result itself. The first risk below covers large flag counts.
- The placeholder goes. The empty states replace it.

**Files.** `src/http/handlers/dashboard.rs`, `resources/js/pages/Dashboard.tsx`, a new
`resources/js/components/environment-cards.tsx`, `tests/dashboard.rs`.

**Accept when**

- [x] `/dashboard` opens the first protected environment, and each card opens its own
- [x] The table shows each flag's State in the environment, its Elsewhere and Draft open
- [x] "Only flags that differ" keeps the flags that don't read "Same everywhere", across pages
- [x] An unknown `?environment` opens the default environment

### D2. Add the summary tiles

**Goal.** Four numbers about the environment above the table.

- Flags on, Last publish, Readers and Open drafts, as decided above.
- The tiles sit in a grid of four that wraps, like the canvas's.

**Files.** `src/http/handlers/dashboard.rs`, `resources/js/pages/Dashboard.tsx`,
`tests/dashboard.rs`.

**Accept when**

- [x] Open drafts counts a draft only in the environments it reaches, and a new default value
  wherever the flag is on
- [x] Last publish names the latest publish that reached the environment, not the latest
  publish overall
- [x] A draft that reaches a protected environment says it needs an admin

### D3. List who reads the environment

**Goal.** The apps and backends that read this environment, in one card.

- SDK connections, then API keys, each with its link, as decided above.
- An environment with neither says so, with a link to create an SDK connection for editors
  and admins.

**Files.** `src/http/handlers/dashboard.rs`, `resources/js/pages/Dashboard.tsx`,
`tests/dashboard.rs`.

**Accept when**

- [x] The card lists the environment's connections and keys and no others
- [x] A connection or key limited to a project shows its project badge
- [x] An environment with no readers says so

### D4. Show the environment's webhooks

**Goal.** Admins see from the dashboard whether webhooks get this environment's publishes.

- The webhooks that hear the environment, each with its status and its last 24 hours.
- `retry_after` in `src/jobs/deliver_webhook.rs` becomes public, so the card and the job share
  one retry schedule.
- The environment card shows Failing to admins when one of its webhooks is failing.

**Files.** `src/http/handlers/dashboard.rs`, `src/jobs/deliver_webhook.rs`,
`resources/js/pages/Dashboard.tsx`, `tests/dashboard.rs`.

**Accept when**

- [x] Viewers and editors get no webhooks in the props
- [x] Healthy, Failing with the next retry, Gave up, Disabled and No deliveries yet each show,
  from factory deliveries in the tests
- [x] A webhook set to another environment doesn't show

### D5. Count requests per reader

**Goal.** The app knows who reads each environment, how often, and when they last did.

- The `reader_usage` migration and model, and `last_used_at` on `sdk_connections` and
  `api_keys`.
- The counting middleware on the payload and evaluation routes, the `flush-reader-usage` tick
  beside `watch-sdk-payloads` in `src/app.rs`, and the daily task in `src/console/mod.rs` that
  deletes rows older than 30 days.

**Files.** A migration, `src/models/reader_usage.rs`, a middleware under
`src/http/middleware/`, `src/routes/api.rs`, `src/http/handlers/sdk_payloads.rs`,
`src/http/handlers/evaluations.rs`, `src/app.rs`, `src/console/mod.rs`,
`tests/sdk_payloads.rs`, `tests/api_evaluations.rs`.

**Accept when**

- [x] A payload request adds 1 to its connection's hour, and a 304 also adds 1 to `unchanged`
- [x] An evaluation adds 1 to its key's hour, and a 401 adds nothing
- [x] A flush moves `last_used_at` forward
- [x] Counting adds no database query to a request
- [x] Rows older than 30 days are deleted

### D6. Count open streams

**Goal.** The app knows how many streams each connection holds open, across processes.

- The `open_streams` migration and model, a count per connection in `PayloadWatch`, and the
  `record-open-streams` tick, as decided above.

**Files.** A migration, `src/models/open_stream.rs`, `src/listeners/sdk_payloads.rs`,
`src/http/handlers/sdk_streams.rs`, `src/app.rs`, `tests/sdk_streams.rs`.

**Accept when**

- [x] Rows from two processes add up for one connection
- [x] A row older than 30 seconds doesn't count
- [x] A process's row goes once its last stream for the connection closes

### D7. Show traffic on the dashboard

**Goal.** E as drawn.

- Payload requests and Streams open replace Last publish and Readers.
- Each environment card gains its requests in 24 hours and the health chip.
- The Requests per hour card draws 24 hourly points on a hairline grid, with a crosshair and a
  tooltip on hover. It's plain SVG like the canvas's, with no chart package.
- Who reads it gains each reader's requests and last request.

**Files.** `src/http/handlers/dashboard.rs`, `resources/js/pages/Dashboard.tsx`, a new
`resources/js/components/hourly-chart.tsx`, `tests/dashboard.rs`.

**Accept when**

- [x] The chart's 24 points match `reader_usage` for the environment's readers
- [x] The health chip reads Quiet for an environment whose readers made no request in 24 hours
- [x] A reader silent for 7 days or more gets the amber mark
- [x] Hours show in the browser's time zone

## Risks

- **Elsewhere and `?differs` load every flag's readings.** That's fine at hundreds of flags.
  At thousands, the readings want a query of their own, grouped by flag and environment,
  instead of loading rules.
- **Open drafts runs a review per open draft.** That's cheap while drafts are few. If it gets
  slow, the reached environments can be stored on the revision at publish time, where
  `webhooks::published` already has them. Last publish ran up to 20 diffs until stage 2
  replaced it.
- **No deploy in the specs runs `schedule:run`.** Without it the daily task never runs, and old
  `reader_usage` and `open_streams` rows stay. The dashboard's numbers stay right, since it
  reads by time, but the tables grow.
- **A crash loses up to 10 seconds of counts.** That's fine for a dashboard. Billing would need
  more.
- **`reader_usage` grows with readers.** 100 readers over 30 days is 72,000 rows.

## Workflow

- The work runs as one cycle, [`.cycles/dashboard/`](../../.cycles/dashboard/), on
  `feat/dashboard`. Its `tasks.md` has one task per step, then the as-built specs and the PR,
  with one commit per task.
- When the Dashboard milestone and its tickets exist in Linear, the folder takes the first
  ticket's name, as the cycles README says.
- The as-built task also recorded the Redesign milestone as merged in PRs #62 to #70.

## As-built notes

1. **The second tile reads "Requests, 24 hours", not "Payload requests".** It counts every
   reader's requests, API key evaluations included, as the cards and the chart do. The share
   answered 304 is of all of them, since an evaluation never answers 304.
2. **A reader's created date left Who reads it in stage 2**, as on the canvas. Each reader
   shows its requests and its last request instead, or "Never used".
3. **Streams count for 30 seconds.** D6 first summed the rows of the last minute, and D7 moved
   it to the 30 seconds planned here.
4. **`open_streams` has no model.** Only `src/actions/open_streams.rs` touches it, through
   `db::table`. `ReaderUsage` is a model, with a factory for the tests.
5. **The reader is `ReaderId`** in `src/actions/reader_usage.rs`, since `Reader` was already the
   dashboard's list row. The middleware lives in `src/http/middleware/reader_usage.rs`: a
   module named `count_reader_usage` clashes with the function.
6. **A flush skips readers deleted since their request**, so one foreign key can't fail the
   batch, and writes `last_used_at` through `db::table`, so no model event or `updated_at`
   fires.
7. **The chart reads the time zone through `useSyncExternalStore`.** A server render and
   hydration both label the hours in UTC, then the browser's own zone takes over, so the two
   never disagree. A tap picks an hour on a phone, and vertical scrolling still works over
   the chart. The hidden table sits in an `sr-only` div, since a table won't shrink to 1px.
8. **Smaller choices.** Last change shows the flag's `updated_at` as a date, as `/flags`
   does. The rollout bar shows for a single rollout only. Open drafts links to
   `/flags?status=draft`. The side cards sit under the flags, two to a row from `lg`, and
   move beside them at `2xl`. The y axis tops out at 2, 4, 6, 8 or 10 times a power of ten,
   so its middle label stays whole.
