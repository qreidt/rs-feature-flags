# Tasks: Stop using PostgreSQL as the cache

See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `fix/keep-the-payload-in-memory`, cut from `fix/build-the-payload-once`. One commit per task,
with its checkbox update in the same commit.

- [ ] **1. Keep the cache in Redis**
  - `CACHE_STORE=redis` in `.env.example`, the concurrency tests, CI and the load test, and a
    migration that drops `cache` and `cache_locks`.
  - Test that the sign-in limit counts across two instances.
  - Done when: every test passes with Redis and without the tables.
  - Commit: `feat(CQR-283): keep the cache in redis`.
- [ ] **2. Serve payloads from memory**
  - `src/actions/payloads.rs`, the handler's own ETag and 304, the streams, and a version that never
    repeats.
  - Done when: a repeated read neither parses nor hashes, and the tests for reads, streams and two
    instances pass.
  - Commit: `feat(CQR-283): serve payloads from memory`.
- [ ] **3. Keep serving when Redis is down**
  - Reads fall back to the copy, or to the database. A bump that fails is queued.
  - Done when: the new tests pass with a Redis that can't be reached.
  - Commit: `feat(CQR-283): keep serving payloads when redis is down`.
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
