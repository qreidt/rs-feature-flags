# Tasks: Compress the SDK payload, and serve it from memory

See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `feat/compress-the-payload-and-serve-it-from-memory`, cut from `main`. One commit per task,
with its checkbox update in the same commit.

Tasks 2 to 4 are CQR-284, and 5 to 9 are CQR-285. Every task leaves the app working, so the branch
could stop after any of them.

- [x] **1. Get the load tests ready**
  - k6 asks for gzip, and `payloads` and `publish-storm` print Gbit/s.
  - `streams.mjs` learns the new ETags two seconds after each publish, with `cache: 'no-cache'`.
  - `outage` stops Redis for 10 seconds as well. It checks that no read fails or takes over a second
    while PostgreSQL or Redis is stopped.
  - Done when: `--smoke` passes, except for the new `outage` checks. Today's code has to fail the one
    with PostgreSQL stopped, and may fail the one with Redis stopped, where one read waits a second.
  - Commit: `test(CQR-284): get the load tests ready for compressed payloads`.
  - Result, 2026-12-25: `--smoke` passes but for three of the new `outage` checks. With PostgreSQL
    stopped 8 reads failed, and the slowest ran into k6's 10-second limit. With Redis stopped none
    failed, and the slowest took just over a second. Before any change to the app all 574 tests passed.
- [x] **2. Send the payload compressed**
  - Add `flate2`. Each build makes the gzip copy once, on a blocking thread, and keeps it beside the
    plain one.
  - `sdk_payloads::show` picks the copy by `Accept-Encoding`, with `Vary` and one weak ETag for both.
  - Done when: the gzip body unpacks to the plain one, a client without gzip gets plain JSON, and the
    header, the 304 and the stream's event have the same ETag.
  - Commit: `feat(CQR-284): send the payload compressed`.
  - Result, 2026-12-25: 576 tests pass, 2 of them new. The gzip body unpacks to the plain one, and
    `gzip;q=0`, `br` and no header at all get plain JSON. Both copies, the 304 and the stream's event
    carry one weak ETag.
- [x] **3. Leave out what every SDK can miss**
  - `"rollout": null`, and an off flag's default value, in Rust, in the SDK's type and in
    `tests/fixtures/sdk-payload.json`. The SDK becomes 0.3.1.
  - Done when: `evaluation-cases.json` passes in both languages, and the evaluator from SDK 0.3.0 gives
    the same results for the new fixture as for the old one.
  - Commit: `feat(CQR-284): leave empty rollouts and off flags' defaults out of the payload`.
  - Result, 2026-12-25: 577 tests pass in Rust and 497 in TypeScript, with two new cases in
    `evaluation-cases.json`: an off flag without its default, and an on flag whose default is `null`.
    SDK 0.3.0's evaluator gave the same answer for the old and the new fixture in 2,700 checks, 540
    users by 5 flags.
- [x] **4. Measure the compression**
  - `node tests/load/run.mjs --only payloads,publish-storm`, at the large size.
  - Done when: CQR-284 has Gbit/s, CPU and memory from before and after.
  - Commit: `docs(CQR-284): record the load test`.
  - Result, 2026-12-25: the large run of `--only payloads,publish-storm` passes every check. "Before"
    is the run from that morning in the plan. The numbers are in CQR-284 too.

    | | Before | After |
    |---|---|---|
    | 5,000 reads a second | 2.41 Gbit/s, p95 0.96 ms | 0.18 Gbit/s, p95 0.70 ms |
    | App | 1.30 CPU, 82 MiB at peak, 73 MiB after a minute | 1.24 CPU, 108 MiB, 78 MiB |
    | With a publish every second | 20.56 Gbit/s, p95 388 ms | 1.48 Gbit/s, p95 13 ms |
    | Publishes that went live, of 59 | 46 | 59 |
    | App | 1.61 CPU, 290 MiB at peak | 1.25 CPU, 183 MiB |

- [x] **5. Keep client keys in memory**
  - `watch-sdk-payloads` runs when the server starts and then every second, with or without streams. It
    keeps the SDK connections by client key, and which environments and projects the API keys read.
  - Payload reads and streams find their connection there. An unknown key costs one query before its
    404. Deleting a connection takes its key out at once on that server.
  - The two queries get one second. When they fail, the last list stays, and it's reported once.
  - Done when: a read with a known key runs no query for it, also while `sdk_connections` is locked, and
    a deleted key is a 404 on a second server after its next tick.
  - Commit: `feat(CQR-285): find client keys in memory`.
  - Result, 2026-12-25: 584 tests pass, 7 of them new. A known key runs no query for it, and is
    answered while `sdk_connections` is locked and while every query fails. That tick gives up after a
    second, and an outage of any length is reported once. A deleted key is a 404 at once on the server
    that deleted it, and on the second one after its next tick. A stream opened before a server's
    first list outlasts the outage.
- [x] **6. Prepare payloads in the tick**
  - Each run brings the payload of every environment and project in use up to Redis' version, then
    wakes the streams. It drops payloads nobody uses any more. A build gets 10 seconds.
  - The finished payload stays until the new one is ready, also when a build fails.
  - After an hour the tick builds a payload again. If that finds a change under the same version, it
    raises the version.
  - Done when: the first read after a change and a tick builds nothing, three changes between two ticks
    end in one build, and a change nobody announced reaches a second server.
  - Commit: `feat(CQR-285): prepare payloads in the tick`.
  - Result, 2026-12-25: 589 tests pass, 5 of them new. Three changes between two ticks end in one
    build, and the next read builds nothing, for client keys and for API keys. The old payload
    outlasts failed builds, which are reported once. A payload nobody reads any more leaves memory at
    the next tick. A change nobody announced reaches a second server, whose own payload wasn't due
    yet.
- [x] **7. Answer reads from memory**
  - Payload reads, streams and evaluations take the payload in memory without asking for the version. A
    request with `Cache-Control: no-cache` or `max-age=0` still asks.
  - Tests that write and then read run the tick in between.
  - The flag page says "Apps get it within a few seconds." A comment in the SDK says that its
    `no-cache` is for the server too.
  - Done when: a read from memory runs no query and no cache call, a read gets the old payload while
    `flags` is locked, and a refresh gets the new one from a second server that hasn't ticked.
  - Commit: `feat(CQR-285): answer reads from memory`.
  - Result, 2026-12-25: 593 tests pass in Rust and 497 in TypeScript, 5 of them new. A read is
    answered while every query and every cache call fails, and it reports nothing, so it asks for
    neither. While `flags` is locked a read gets the old payload. A refresh gets the new one from a
    second server that hasn't ticked, and 100 refreshes at once share one build. A stream outlasts a
    failed build, which used to end it.
- [x] **8. Share finished payloads through Redis**
  - A build stores its gzip copy under its version, environment and project for a minute. A server
    without that version looks there before it builds.
  - Done when: a second server serves a change without reading `flags`, two publishes at once end on the
    newer payload in Redis and on both servers, and an entry that can't be read is built again.
  - Commit: `feat(CQR-285): share finished payloads through redis`.
  - Result, 2026-12-25: 596 tests pass, 3 of them new. A second server serves a change while `flags`
    is locked, with the same bytes and ETag as the server that built it. Changes made at once, with
    both servers looking for them, end on the newest payload on both, and on a third that can only
    take it from Redis. An entry that isn't a payload is reported, built again and replaced.
- [x] **9. Keep request counts when PostgreSQL is down**
  - `flush-reader-usage` writes in one transaction, and puts the counts back when it fails.
  - Done when: the flush after a failed one writes every count once, and last-used times are right.
  - Commit: `fix(CQR-285): keep request counts when a flush fails`.
  - Result, 2026-12-25: 597 tests pass, 1 of them new. It fails two flushes in a row after the SDK
    connection's counts are in and before the API key's are. The next flush leaves both hours at 2
    requests, and both last-used times at the later one. Without the transaction the connection's hour
    ends at 5.
- [x] **10. Measure the whole**
  - `node tests/load/run.mjs --only payloads,breaking-point,streams,publish-storm,outage`, at the large
    size.
  - Done when: every check passes, or the issue says what limits it, and CQR-285 has the numbers from
    before and after.
  - Commit: `docs(CQR-285): record the load tests`.
  - Result, 2026-12-25: every check of the large run passes (`target/load/2026-12-26T01-03-45-459Z`).
    "Before" is the run from that morning in the plan. The numbers are in CQR-285 too.

    | | Before | After |
    |---|---|---|
    | 5,000 reads a second | p95 0.96 ms | p95 0.79 ms |
    | CPU for those | App 1.30, PostgreSQL 0.36, Redis 0.19 | App 0.56, PostgreSQL 0.01, Redis 0.00 |
    | With a publish every second | p95 388 ms, 46 of 59 publishes live | p95 0.35 ms, all 60 live |
    | CPU for those | App 1.61, PostgreSQL 0.38, Redis 0.11 | App 0.54, PostgreSQL 0.06, Redis 0.00 |
    | 5,000 streams, the last one told after | 0.95 s | 0.45 s |
    | PostgreSQL stopped for 10 seconds | 1,982 of 136,606 reads failed, the slowest took 11.2 s | None of 198,001 failed, the slowest took 0.03 s |
    | Redis stopped for 10 seconds | Not in the large run | None failed, the slowest took 0.02 s |
    | `breaking-point` | 8,000 reads, 2,880 evaluations a second | 8,800 reads, 2,560 evaluations a second |

    `breaking-point` hardly moved, because the load generator sets it now. At 9,600 reads a second the
    app had a p95 of 0.45 ms and used 0.92 of its 2 CPUs, but k6 never sent 0.24% of the reads, and
    0.1% is the limit. Before, the app's CPUs were full at 8,800. So I ran five rates for a minute
    each, with a second client asking the same app every 5 ms:

    | A second | p95 | Failed or never sent | App | Longest wait of the second client |
    |---|---|---|---|---|
    | 9,600 reads | 0.34 ms | 0.02% | 0.85 CPU | 11 ms |
    | 12,800 reads | 0.38 ms | 0.03% | 1.09 CPU | 17 ms |
    | 16,000 reads | 0.58 ms | 0.19% | 1.32 CPU | 22 ms |
    | 20,000 reads | 6.8 ms | 0.12% | 1.55 CPU | 37 ms |
    | 3,200 evaluations | 5.7 ms | 0.06%, refused with a 503 | 1.61 CPU | 30 ms |

    One app holds 12,800 reads or 3,200 evaluations a second within the limits. At 16,000 and 20,000
    reads the app answered every read it got, and only k6 fell short.

- [x] **11. Update `.specs/` to as-built (mandatory)**
  - The pages in the plan, with #75 to #85 recorded as merged.
  - Commit: `docs(CQR-285): record the as-built payload`.
  - Result, 2026-12-25: `architecture.md` has a section for both issues, the new test counts and the
    known gaps, and `product.md`, `roadmap.md` and the admin UI page say when a change reaches apps.
    The plan has its as-built deltas. #75 to #85 are recorded as merged. Tasks 3 and 7 said 1,288
    TypeScript tests, which counted the old worktrees too. This checkout has 497.
- [x] **12. Open the PR and update Linear**
  - Push the branch and open one PR against `main` for both issues.
  - Move CQR-284 and CQR-285 to In Review and link the PR. File the ticket for saved groups on their
    own URL.
  - Commit: `docs(CQR-285): hand off the cycle`.
  - Result, 2026-12-25: opened [#87](https://github.com/qreidt/rs-feature-flags/pull/87) against
    `main`. CQR-284 and CQR-285 are In Review with the PR linked. Saved groups on their own URL is
    [CQR-286](https://linear.app/cqr/issue/CQR-286).
