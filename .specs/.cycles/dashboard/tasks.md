# Tasks: Build the dashboard

No Linear issue yet. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress,
`[x]` done.

Branch: `feat/dashboard`, cut from `main`. One commit per task, with its checkbox update in the
same commit. Until the tickets exist, commits use `dashboard` as their scope.

- [x] **1. Pick an environment and list its flags (D1)**
  - Write the D1 rows of `tests/dashboard.rs` and `lib/dashboard.test.ts`, and see them fail.
  - Build approach 1: the query, the states and Elsewhere, the cards, the table, its Switch and
    the empty states. The placeholder goes.
  - Done when: all seven gates pass.
  - Commit: `feat(dashboard): pick an environment and list its flags`.
  - Result, 2026-12-17: 10 tests in `tests/dashboard.rs` failed on the missing props, then
    passed, and `lib/dashboard.test.ts` has 15 rows. Built per approach 1. The states, Elsewhere
    and the environment pick live in `FlagStates` in `src/actions/dashboard.rs`, and the handler
    pages what the filter keeps. The props are `environments`, `environment`, `total_flags`,
    `flags`, null with no environments, and `filter`.
  - As-built: Last change shows the flag's `updated_at` as a date, as `/flags` does. The rollout
    bar shows for a single rollout only, since one bar can't stand for several. `elsewhereText`
    joins three or more environments with `Intl.ListFormat`, as in "canary, development, and
    staging".
  - Checked in the built-in browser on the seeded data: the switch adding `differs=1`, a card
    keeping it, 375 px dark with the table scrolling inside its card, and 1280 px light, as the
    admin and the viewer, who gets no Create flag. All seven gates pass, with 515 cargo tests and
    434 Vitest in the repo.
- [x] **2. Add the summary tiles (D2)**
  - Write the D2 rows of `tests/dashboard.rs`, and see them fail.
  - Build approach 2: Flags on, Last publish, Readers and Open drafts.
  - Done when: all seven gates pass.
  - Commit: `feat(dashboard): add the summary tiles`.
  - Result, 2026-12-17: 3 tests in `tests/dashboard.rs` failed on the missing `tiles`, then
    passed. `lib/dashboard.test.ts` gained 17 rows for `ago`, `draftsText` and `readersText`.
    Built per approach 2 as `Tiles` in `src/actions/dashboard.rs`, one `tiles` prop, null with no
    environments, drawn by `components/dashboard-tiles.tsx`.
  - As-built: Last publish skips revisions with no `published_at`, since PostgreSQL sorts nulls
    first. Its value says how long ago, as in "6 days ago". Open drafts links to
    `/flags?status=draft` and, in a protected environment, says only an admin publishes there.
  - Checked in the built-in browser as the admin at 1280 px light, on the seeded data. All seven
    gates pass, with 518 cargo tests and 451 Vitest in the repo.
- [x] **3. List who reads the environment (D3)**
  - Write the D3 rows of `tests/dashboard.rs`, and see them fail.
  - Build approach 3.
  - Done when: all seven gates pass.
  - Commit: `feat(dashboard): list who reads the environment`.
  - Result, 2026-12-17: 2 tests in `tests/dashboard.rs` failed on the missing `readers`, then
    passed. Built per approach 3 as a `readers` prop, drawn by `components/readers-card.tsx`.
  - As-built: `EnvironmentDetails` in `src/actions/dashboard.rs` loads the tiles and the readers
    together, and the Readers tile counts the same list, so the two can't disagree. A
    connection links to its page and a key to `/api-keys`. The side cards sit under the flags,
    two to a row from `lg`, and move beside the flags at `2xl`.
  - Checked in the built-in browser as the admin at 1280 px dark and 375 px, with no page
    overflow. All seven gates pass, with 520 cargo tests and 451 Vitest in the repo.
- [x] **4. Show the environment's webhooks (D4)**
  - Write the D4 rows of `tests/dashboard.rs`, and see them fail.
  - Build approach 4, with `retry_after` made `pub`.
  - Check stage 1 in the built-in browser at 375 px and 1280 px, light and dark, as the seeded
    viewer, editor and admin.
  - Done when: all seven gates pass.
  - Commit: `feat(dashboard): show the environment's webhooks`.
  - Result, 2026-12-17: 5 tests in `tests/dashboard.rs` failed on the missing `webhooks`, then
    passed. `lib/dashboard.test.ts` gained 13 rows for the webhook texts. Built per approach 4
    as `WebhookRow` in `src/actions/dashboard.rs`, `components/webhooks-card.tsx` and a Failing
    chip on the environment cards. All seven gates pass, with 525 cargo tests and 464 Vitest in
    the repo.
  - Checked stage 1 in the built-in browser with a test webhook on development, made in the app
    and pointed at a closed local port, then sent a test delivery. As the admin, at 375 px and
    1280 px, light and dark: development's card shows Failing, and the Webhooks card shows
    "0 of 1 event delivered in 24 hours" and "Next retry in 1 minute", with no page overflow. As
    the editor and the viewer, the props have no `webhooks` key, and neither the card nor the
    chip shows. Create flag shows for the editor only.
  - Found in passing: `components/webhook-form.tsx` crashes when it shows "Choose at least one
    event", because its `ErrorMessage` sits outside a `Field`. It's outside this cycle.
- [x] **5. Count requests per reader (D5)**
  - Write the D5 rows of `tests/sdk_payloads.rs` and `tests/api_evaluations.rs`, and see them
    fail.
  - Build approach 5: the two migrations, the model, the counts, the middleware, the tick and
    the daily prune.
  - Done when: all seven gates pass.
  - Commit: `feat(dashboard): count requests per reader`.
  - Result, 2026-12-17: 4 tests in `tests/sdk_payloads.rs` and 2 in `tests/api_evaluations.rs`
    failed to compile on the missing model, action and columns, then passed. Built per
    approach 5. All seven gates pass, with 531 cargo tests and 464 Vitest in the repo.
  - As-built: the reader is `ReaderId` rather than `Reader`, which the dashboard already uses
    for its readers list. `ReaderId::name` and `ReaderId::named` wrap the hidden context
    value. The middleware is `src/http/middleware/reader_usage.rs`: a module named
    `count_reader_usage` clashes with the function. `flush` skips readers deleted since their
    request, so a foreign key can't fail the whole batch, and `last_used_at` is written through
    `db::table`, so no model event or `updated_at` fires.
  - Migrated the dev database, whose running server would otherwise fail on the new columns.
- [x] **6. Count open streams (D6)**
  - Write the D6 rows of `tests/sdk_streams.rs`, and see them fail.
  - Build approach 6.
  - Done when: all seven gates pass.
  - Commit: `feat(dashboard): count open streams`.
  - Result, 2026-12-17: 3 tests in `tests/sdk_streams.rs` failed to compile on the missing
    action and method, then passed. Built per approach 6. All seven gates pass, with 534 cargo
    tests and 464 Vitest in the repo. Migrated the dev database.
  - As-built: `src/actions/open_streams.rs` holds the tick (`record`), the daily `prune` and
    `count_in(environment)`, which D7 reads. It sums the rows written in the last minute, so a
    process that stopped without its last tick stops counting after a minute. The table has no
    model: only these three functions touch it, through `db::table`. `PayloadWatch::streams`
    still counts listeners, which the watch tick and the stream tests rely on;
    `open_counts` is the new per-connection count.
- [x] **7. Show traffic on the dashboard (D7)**
  - Write the D7 rows of `tests/dashboard.rs` and `lib/hourly-chart.test.ts`, and see them fail.
  - Build approach 7: the props, the two tiles, the health chips, the chart and the readers'
    requests.
  - Check board E in the built-in browser at 375 px and 1280 px, light and dark, as the seeded
    viewer, editor and admin, with traffic from requests made to the local payload URL.
  - Done when: all seven gates pass.
  - Commit: `feat(dashboard): show traffic on the dashboard`.
  - Result, 2026-12-17: 4 new tests in `tests/dashboard.rs`, and 2 stage 1 tests moved from
    `failing` to `health`, failed without the new code, then passed. The 2 Last publish and
    Readers tile tests went with those tiles. `lib/hourly-chart.test.ts` failed on the missing
    module, then passed, as did the new `lib/dashboard.test.ts` rows. All seven gates pass,
    with 536 cargo tests and 495 Vitest in the repo. In the browser, 40 requests to the
    development payload URL, 30 of them 304s, showed as 40 on its card, "75% answered unchanged
    (304)", and one point in the current hour. Staging read Quiet and production No readers.
    Checked at 1280 px and 375 px, light and dark, as admin, editor and viewer. Development read
    Failing to the admin, from the test webhook kept from task 4, and Healthy to the others.
  - As-built: the tile is "Requests, 24 hours", not "Payload requests", because the count
    includes API key evaluations, as the spec's readers do. `count_in` now uses the spec's 30
    seconds. `src/actions/reader_usage.rs` gained `Traffic`, read once per page: the 24 hours,
    each environment's total and each reader's. A reader's created date left the card, as on
    the canvas, so `Reader` no longer sends it. The chart reads the time zone through
    `useSyncExternalStore`, so a server render and hydration both use UTC first. A tap picks an
    hour on a phone, and the hidden table sits in an `sr-only` div, since a table won't shrink
    to 1px and widened the page at 375 px.
- [x] **8. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md` if the domain gains terms, `roadmap.md`,
    `.specs/README.md`, `features/admin-ui/README.md`, `features/admin-ui/dashboard.md` and
    `.cycles/README.md`.
  - Record the Redesign milestone as merged in PRs #62 to #70.
  - Commit: `docs(dashboard): record the as-built dashboard`.
  - Result, 2026-12-17: all seven files updated. `dashboard.md` is implemented, with its 25
    checks ticked and eight as-built notes. `product.md` gains the term Reader. The roadmap,
    `.specs/README.md` and the cycles index record Redesign as merged in PRs #62 to #70 on
    2026-12-17. The index also records feature 11's PRs #58 to #61 as merged on 2026-12-11,
    which it still called in review. Architecture records the webhook form's crash from task
    4 as a known gap.
- [x] **9. Open the PR**
  - Push the branch and open a PR against `main`.
  - If the Linear tickets exist by then, link them and rename this folder after the first.
  - Commit: `docs(dashboard): hand off the cycle`.
  - Result, 2026-12-17: pushed `feat/dashboard` and opened
    [PR #71](https://github.com/qreidt/rs-feature-flags/pull/71) against `main`. Linear has no
    Dashboard milestone yet, so no ticket is linked and the folder keeps its name.
