# Plan: Cache the SDK payload until a flag changes

CQR-230. Planned 2026-12-06. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small, about 2 hours. One `cache::remember` around CQR-229's loader, a
counter, and the listeners that bump it.

## What changes

| Area      | Today                                               | After this cycle                                                    |
|-----------|-----------------------------------------------------|---------------------------------------------------------------------|
| Endpoint  | Every request loads the environment's flags         | Built once per environment and version, kept an hour                |
| Counter   | None                                                | `sdk:payload:version`, bumped after every write a payload reads     |
| Listeners | `handle_example` only                               | Plus 12 in `src/listeners/sdk_payloads.rs`                          |
| Toggle    | `upsert` on the row, which fires no model events    | The same `upsert`, then a direct bump                               |

## Approach

### 1. The counter

`src/listeners/sdk_payloads.rs` holds the key and two functions the handlers share:

```rust
pub const VERSION: &str = "sdk:payload:version";

/// The current payload version, `0` before the first write.
pub async fn version() -> laravel::Result<i64> {
    Ok(cache::get(VERSION).await?.unwrap_or(0))
}

/// Starts every environment's payload afresh on its next request.
pub async fn bump() -> laravel::Result<()> {
    cache::increment_or_add(VERSION, 1, 30.days()).await?;
    Ok(())
}
```

### 2. The cached payload

`sdk_payloads::show` loads the connection's environment, reads `version()`, and builds
the payload inside `cache::remember(format!("sdk:payload:{}:{version}", environment.id),
1.hour(), ..)`. The connection lookup stays outside the cache (decision 8), so a
deleted connection's key is a 404 at once. `CacheHeaders` still hashes the body, so the
ETag doesn't change when the payload comes from the cache.

### 3. The listeners

One listener per model and event, 12 in all, each a one-line call to `bump()`. A
`macro_rules!` in the same file writes them from a list of `name: Event<Model>` pairs,
so the list reads as the table of what bumps:

| Model            | `Created` | `Updated` | `Deleted` |
|------------------|-----------|-----------|-----------|
| `Flag`           | yes       | yes       | yes       |
| `Environment`    | yes       | yes       | yes       |
| `FlagEnvironment`| yes       | yes       | yes       |
| `TargetingRule`  | yes       | yes       | yes       |
| `SdkConnection`  | no        | no        | no        |

Listeners are discovered from the `app` crate, so `src/listeners/mod.rs` only declares
`pub mod sdk_payloads;`.

### 4. The toggle

Found while planning: `flags::environments::update` turns a flag on or off with
`FlagEnvironment::upsert`, one statement on the unique pair so quick flips can't write
two rows (CQR-211). `models.md` lists `upsert` among the writes that fire no events, so
no listener would see a toggle. The handler calls `bump()` after the `upsert` instead of
giving up the single statement. The rule form's `first_or_create` on the row does fire
`Created`.

### 5. Tests

`tests/sdk_payloads.rs`, beside CQR-229's tests:

| Test                                             | Checks                                                                   |
|--------------------------------------------------|--------------------------------------------------------------------------|
| A second request comes from the cache            | A flag created with `quietly()` between two requests isn't in the second |
| A deleted connection's key is gone at once       | 200, delete the connection, then 404                                     |
| Turning a flag on and off shows up               | `PUT /flags/{key}/environments/{env}` as an admin flips `enabled` in the next payload, both ways |
| Editing and deleting a flag shows up             | A new default value, then the flag gone                                  |
| Creating a flag shows up                         | A second flag appears                                                    |
| Adding, editing and deleting a rule shows up     | The rule appears, its value changes, it's gone                           |
| Moving a rule shows up                           | `PUT .../position` with `up` swaps the two rules' order in the payload   |
| A rollout change shows up                        | `PUT .../rollout` changes the percentage in the payload                  |
| Editing an environment shows up                  | A new environment key in the payload                                     |
| Deleting an environment bumps the counter        | Its connections cascade, so the version is checked directly              |
| SDK connections leave the counter alone          | Creating, renaming and deleting one keeps `version()` where it was       |

### 6. Dev server check

On `localhost:8000`, `curl` the seeded key, toggle `checkout-redesign` in `development`
from the flag page, and `curl` again: the payload changes. The local `.env` keeps the
cache in memory, so a server restart starts empty.

## Risks

- **Listeners and the test transaction.** Each test runs in a transaction that's never
  committed, and model event listeners wait for the commit. If they never run in
  tests, the tests use the HTTP routes and a framework hook to flush them, or the
  listeners' effect is checked through `event::fake` plus a direct call to `bump`.
  Not `#[listener(at_dispatch)]`: bumping before the commit lets a request cache the
  old rows under the new version for an hour.
- **`#[listener]` inside `macro_rules!`.** If discovery misses listeners a macro writes,
  the 12 are written out by hand.
- **`cache::get` on a counter.** If a counter written by `increment_or_add` doesn't read
  back as `i64`, `version()` reads it with `increment(VERSION, 0)` instead.

## Known gaps this cycle leaves

- Writes that skip events don't bump: seeders run `without_events`, and bulk query
  writes skip events too. Their changes reach apps within the hour. Nothing in the app
  writes flags that way today besides the toggle, which bumps itself.

## As-built notes

1. **The toggle bumps the version itself.** As approach 4 planned: without the direct
   `bump()` after its `upsert`, the toggle test fails and apps would keep the old state
   for up to an hour.
2. **Listeners run in tests.** The test transaction never commits, yet model event
   listeners still ran after each write, so none of the first risk's fallbacks were
   needed.
3. **Writes outside the app wait for the next bump.** On the dev server, a
   `default_value` changed with SQL stayed out of the payload until the next toggle,
   which showed it. Changing rows by hand needs a write through the app, or up to an
   hour, before apps see it.
