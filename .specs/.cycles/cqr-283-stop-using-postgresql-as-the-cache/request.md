# Request: Stop using PostgreSQL as the cache

|                  |                                                                                          |
|------------------|------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-283](https://linear.app/cqr/issue/CQR-283/stop-using-postgresql-as-the-cache), team `CQR`, project "rs-feature-flags", part of CQR-272. |
| **Branch**       | `fix/keep-the-payload-in-memory`, cut from `fix/build-the-payload-once` (CQR-277, PR #78), whose code this replaces. The PR targets that branch. |
| **User framing** | "Based on the following tickets, I want you to tackle one at a time. Start by starting a cycle with a plan and tasks md files. Commit them, and then implement one task a time. Remember to commit after finishing each task. Open the PR when done and go to the next. If a PR depends on another issue, aim that PR towards the other branch." |
| **Type**         | Performance. The cache store, the payload read path, the streams, a migration, CI and the load test. |
| **Size**         | Medium.                                                                                  |
| **Blocked by**   | CQR-277, which rewrote how a payload is built.                                           |
| **Blocks**       | CQR-280 and CQR-281.                                                                     |
| **Refined**      | No question round. The message came without its list of tickets, so the set is the project's open issues, CQR-273 to CQR-283. |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

No cache read or write reaches PostgreSQL, and a payload read no longer parses or hashes the
payload.

Today every payload read queries the `cache` table twice, for the version and for about 600 KB of
JSON with 1,000 flags. That was 99% of the database's query time in the load test. The app then
parses the payload, writes it out again and hashes it, about 6 ms of CPU for each read, even when it
answers 304.

## Decisions (from the ticket)

1. Redis is the shared store, with `CACHE_STORE=redis`. The `failover` store isn't used, since the
   version could go back to an old one.
2. Each process keeps the finished body and its ETag per environment and project, and replaces them
   when the version changes. Reads and streams answer from there. The handler sends the ETag itself.
3. Memory alone isn't enough. Each process would have its own version and its own sign-in limit.
4. When Redis is down, payload reads answer from the copy in memory.
5. Sessions and the queue stay in PostgreSQL.
6. Evaluations from the same copy come with CQR-280.

**Left open:** where Redis runs in production. That's the user's to decide.

## Acceptance criteria

- [ ] No query touches a `cache` table in the load test's `slowestQueries`, and the tables are gone
- [ ] A publish reaches readers on two app instances, and no reader gets an old payload after it
- [ ] The sign-in limit still counts across app instances
- [ ] `node tests/load/run.mjs --only payloads,breaking-point,streams` is run before and after, and
      both results are in the issue. Before: 300 payload reads a second, 26% of 5,000 streams told in
      time
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
