# Plan: Test how the app behaves under stress

See [`request.md`](./request.md) for the brief and [`tasks.md`](./tasks.md) for progress.

## Approach 1: concurrency tests

`tests/concurrency.rs`, with `concurrent()` in `src/testing.rs`.

- `concurrent()` is `configure()` without `refresh_database()`, so writes commit and each request
  has a connection of its own. It borrows one of four databases,
  `test-rs-feature-flags-concurrency-1` to `-4`, held by a lock file while the test runs. That
  keeps at most 4 tests running at once, under PostgreSQL's default of 100 connections.
- The cache is the `database` store and the pool holds 10 connections, as in production.
- A test makes its race instead of hoping for one. It holds a lock, sends the requests, waits until
  PostgreSQL shows them all waiting, then lets go.

What the code suggests goes wrong, before any run:

| # | What can happen | Where |
|---|---|---|
| B1 | An editor's publish carries a production change they may not publish. The review runs before the flag is locked. | `flags/revisions/publications.rs` |
| B2 | Parallel sign-ins pass the 5-attempt limit, which is counted after the password check. | `session.rs` |
| B3 | A publish and a discard of one draft both succeed, and the discarded draft goes live. | `actions/revisions.rs`, `flags/revisions.rs` |
| B4 | After each publish, every waiting reader rebuilds the same payload. | `sdk_payloads.rs` |
| B5 | Two admins inviting one email at once create two pending invitations. | `invitations.rs` |

## Approach 2: load tests

`tests/load/`, run by hand, plus a `load` seeder.

- `Containerfile` builds the frontend and the Linux release binary. `run.mjs` starts everything,
  runs the scenarios one at a time, saves the results and removes what it started.
- The app gets 2 CPUs and 1 GiB, PostgreSQL 18 gets 2 CPUs and 2 GiB, the queue worker gets half
  a CPU and 256 MiB. Flags such as `--app-cpus 1` change them.
- k6 and the stream clients run in containers on the same network, so Windows port forwarding
  isn't part of the numbers.
- The data is 1,000 flags in 3 environments, about 3 rules per live flag, one group of 10,000 IDs,
  20 SDK connections, 10 API keys and 5 webhooks.

| Scenario | Load | Passes when |
|---|---|---|
| Payloads | 5,000/s, 90% sending an ETag | p95 under 100 ms, errors under 0.1% |
| Evaluations | 500/s | p95 under 250 ms, errors under 0.1% |
| Streams | 5,000 open, then 5 publishes | 99% get each change within 5 s, app not killed for memory |
| Publish storm | The payload load plus one publish per second | errors under 0.1%, no stale payload 5 s after the last publish |
| Outage | Database paused 10 s, then one of two app instances restarted | normal p95 again within 10 s, restart drops no requests |
| Slow webhook | One receiver never answers | the other receivers still get theirs within 30 s |
| Breaking point | The rate climbs until a limit fails | no pass or fail, reports the highest rate that held |

The limits are a first proposal, since no spec has any. A miss is reported as measured, and the bar
stays where it is. The load tests don't run in CI.
