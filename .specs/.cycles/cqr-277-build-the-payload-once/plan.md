# Plan: Build the payload once after a publish

CQR-277. Planned 2026-12-24. The brief is in [`request.md`](./request.md).

**Size:** small. One type of about 20 lines in the payload handler, and two new tests.

## Cause

`cache::remember` runs its closure for every request that misses. The framework's cache guide says
so. After a publish the version changes, so every request misses until the first build is stored.

## Approach

`PayloadBuilds`, a singleton in `src/http/handlers/sdk_payloads.rs`, maps a cache key to the read
that is under way for it, a `tokio::sync::OnceCell`. A request joins the one that's there or starts
it. The cell runs `cache::remember`, and everyone holding it gets a clone of its result.

- The payload's version is part of the key, so sharing never mixes two versions.
- The map holds `Weak` references. An entry is gone once the last request holding it is answered,
  so nothing stays in memory. CQR-283 changes that on purpose.
- Requests that find the payload cached share that read too, when they overlap.

The ticket tried a `tokio::sync::Mutex`. It passes the test, but the requests behind it take turns.
If a build fails slowly, such as on a database that hangs, each one waits for all the failures ahead
of it and then runs into its own. With the shared cell they all get the first one's error at once.
`laravel::Error` is `Clone`, so it needs no wrapper.

A client can also hang up while its request is building. `OnceCell` then lets one of the others
start over.

`cache::lock` would give one build across processes. Its waiters poll the cache store, which is
PostgreSQL today, so 100 of them would add load at the worst moment. One build per process is what
the ticket asks for.

## Tests

In `tests/concurrency.rs`:

- `readers_arriving_after_a_publish_share_one_build`, no longer ignored.
- `a_failed_build_answers_every_reader_waiting_for_it`, new. 20 readers wait for one build, which is
  held on a table lock. PostgreSQL cancels its query while the lock is still held. All 20 get a 500
  at once, and the next reader gets the payload.
- `readers_outlive_the_one_building_their_payload`, new. The reader that builds goes away, and the
  others still get the payload.

## Docs

`architecture.md` gets the sharing in CQR-230's section. The lines that every pull request in this
set would edit wait for the last one, CQR-281: the cycle index, the `cargo test` row, the "Seven
bugs" gap, and the note on ignored tests in `AGENTS.md`.

## Risks

- **Every waiting request still copies the payload and serializes it.** With 1,000 flags that is a
  few milliseconds of CPU each. CQR-283 sends one finished body instead.
