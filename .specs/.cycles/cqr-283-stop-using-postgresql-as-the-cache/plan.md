# Plan: Stop using PostgreSQL as the cache

CQR-283. Planned 2026-12-24. The brief is in [`request.md`](./request.md).

**Size:** medium.

## What moves where

| | Today | After |
|---|---|---|
| Payload version | `cache` table | Redis |
| Sign-in limit, queue signals, locks | `cache` and `cache_locks` tables | Redis |
| Payload | `cache` table, one row per version for an hour | Each process's memory, the newest only |
| Sessions, queue | PostgreSQL | PostgreSQL |

## The payload isn't stored in Redis

The ticket moves it there along with its version. I keep only the version in Redis, for two reasons:

- **It would fill Redis.** Each version's payload stays for an hour. With 1,000 flags that is 600 KB
  per publish for every environment and project that apps read, so 100 publishes in an hour for 10
  of them take 600 MB of memory.
- **It would save little.** With the copy in memory, a process needs the payload once per publish.
  Building it from the database costs a few milliseconds more than reading and parsing it from
  Redis, and after a publish every process asks at the same moment, before the first one has stored
  it.

## Reads

A new module, `src/actions/payloads.rs`, holds the copies. A copy has the body, its ETag and the
version it was built under. There's one per environment and project.

A request asks Redis for the version, which is one small read, and gets the copy:

1. The copy's version is the current one. The request uses it.
2. The copy was started after the request asked for the version. Its rows are at least as new as
   the request, so it uses that one too. Without this rule, requests that hold two versions at the
   moment of a publish would keep replacing each other's copy, and each would build again.
3. Otherwise the request starts a new copy, and the ones that arrive meanwhile wait for it, as
   CQR-277 has them do. A failed build answers all of them and isn't kept.

A copy lasts an hour at most, as the cached payload did. That bounds how long a write can go unseen
if its process dies between the commit and the bump.

`CacheHeaders` can't be used on this route any more. It never compares `If-None-Match` for a response
that has its own ETag, so it would never answer 304. The handler compares, and sets `Cache-Control`
itself. `CacheHeaders` also gave no ETag to a body over 1 MB, so apps with large saved groups
downloaded the payload every time. Now they get one too.

The body and the ETag stay byte for byte the same, so an app that holds a payload from before the
deploy still gets its 304.

## The version after Redis loses it

`version()` reads `0` when the counter is missing, and the next bump makes it `1`. With copies in
memory that isn't safe: after Redis loses its data, the counter would come back to a number that a
copy still carries, and that copy would be served as current. A missing counter now starts at the
time in microseconds, so it never repeats.

## When Redis is down

- **Reads** use the copy in memory, whatever its version. A process with no copy yet builds one from
  the database. A read waits at most one second for Redis.
- **Writes** save, but can't bump the version. Today the framework would answer 500 after the
  commit, and the change would reach apps an hour later. `bump()` now reports the error and queues a
  job that tries again every 5 seconds for an hour. The queue is in PostgreSQL, so the job outlives
  the process.
- **Signing in** fails, since the limit can't be counted. That's the safe side.

## Tests

- The concurrency tests use Redis. Each test gets a `CACHE_PREFIX` of its own, so nothing has to be
  flushed and a developer's Redis stays as it is.
- New tests cover the 304 and its headers, a body over 1 MB, a lost counter, an unreachable Redis
  with and without a copy, the queued bump, and the sign-in limit across two instances.
- `readers_on_two_instances_only_see_published_payloads` covers the second criterion.

## Docs

`architecture.md`: the stack table, CQR-230's and CQR-259's sections, and Redis as something the
tests need. `AGENTS.md` and `tests/load/README.md` say so too. The cycle index, the test counts and
the known gaps wait for CQR-281, the last pull request of this set.

## Risks

- **`cargo test` now needs Redis**, for `tests/concurrency.rs` alone.
- **The migration drops the tables that a running old version still reads.** A deploy has to set
  `CACHE_STORE=redis` before it migrates.
- **Each process holds its own copies.** That is about 600 KB per environment and project that apps
  read, with 1,000 flags.

## As-built deltas

- **The tick makes up for a failed bump, not a queued job.** The first call that fails or takes over
  a second marks the cache as down in that process. Reads then stop asking and use the copy, and the
  `watch-sdk-payloads` tick asks every second instead. Once Redis answers, the tick bumps. With a
  queued job, each change made during the outage would retry on its own and take the workers' time
  from webhooks. The tick's bump dies with its process, so if the process that made the change stops
  before Redis is back, apps get the change within the hour.
- **The tick's call has no time limit.** The Redis driver replaces a connection that went silent only
  after a call has waited 5 seconds on it, so if every call gave up after one second, it never would.
- **A stream keeps only the ETag.** At first it kept the whole payload it had last named, until that
  payload's content changed. A change in another environment makes a new copy with the same content, so
  streams opened at different times could each hold a different one, 600 KB apiece, for up to an hour.
