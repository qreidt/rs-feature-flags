# Tasks: Stop using PostgreSQL as the cache

See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `fix/keep-the-payload-in-memory`, cut from `fix/build-the-payload-once`. One commit per task,
with its checkbox update in the same commit.

- [x] **1. Keep the cache in Redis**
  - `CACHE_STORE=redis` in `.env.example`, the concurrency tests, CI and the load test, and a
    migration that drops `cache` and `cache_locks`.
  - Test that the sign-in limit counts across two instances.
  - Done when: every test passes with Redis and without the tables.
  - Commit: `feat(CQR-283): keep the cache in redis`.
  - Result, 2026-12-24: 553 tests pass and 6 stay ignored. The new test fails when each instance has
    its own memory store, since the sixth try, with the right password, signs in. It passes 10 times
    out of 10 with Redis.
  - On Windows, Podman has to publish the port on `127.0.0.1`, with `-p 127.0.0.1:6379:6379`. With
    `-p 6379:6379` it only listened on `[::1]`, and every read timed out.
- [x] **2. Serve payloads from memory**
  - `src/actions/payloads.rs`, the handler's own ETag and 304, the streams, and a version that never
    repeats.
  - Done when: a repeated read neither parses nor hashes, and the tests for reads, streams and two
    instances pass.
  - Commit: `feat(CQR-283): serve payloads from memory`.
  - Result, 2026-12-24: 558 tests pass and 6 stay ignored. Five are new. Three of those I ran
    against the code without the rule each covers, and each failed: the hour's limit, a lost
    version's new number, and a reader with an old version taking the newer payload. The five
    concurrency tests that read payloads pass 10 times out of 10.
- [x] **3. Keep serving when Redis is down**
  - Reads fall back to the copy, or to the database. A bump that fails is made up for.
  - Done when: the new tests pass with a Redis that can't be reached.
  - Commit: `feat(CQR-283): keep serving payloads when redis is down`.
  - Result, 2026-12-24: 562 tests pass and 6 stay ignored. Four are new, and the three about payloads
    each failed against the code without the rule it covers.
  - I also paused the Redis container and stopped it, with a throwaway test. The first read waited
    1.0 s and the next ones 0 to 2 ms. A write waited 1.0 s and saved. After an unpause the change
    reached the payload in 10 ms, and after a restart that lost all data, in 0.5 s.
- [ ] **4. Run the load test**
  - `node tests/load/run.mjs --only payloads,breaking-point,streams`, with the result in the issue
    beside the one from before.
  - Commit: `docs(CQR-283): record the load test`.
- [ ] **5. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `AGENTS.md` and `tests/load/README.md`, per the plan.
  - Commit: `docs(CQR-283): record the as-built cache`.
- [ ] **6. Open the PR and update Linear**
  - Push the branch and open a PR against `fix/build-the-payload-once`.
  - Move CQR-283 to In Review and link the PR.
  - Commit: `docs(CQR-283): hand off the cycle`.
