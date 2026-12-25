# Tasks: Tell every open stream about a publish within 5 seconds

See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `fix/tell-every-stream-in-time`, cut from `fix/keep-evaluations-from-killing-the-app`. One
commit per task, with its checkbox update in the same commit.

- [x] **1. Guard the one build per publish**
  - Count one instance's reads of the flags in the test with 200 streams.
  - Done when: it passes 10 times out of 10, and fails when each stream builds its own payload.
  - Commit: `test(CQR-281): hold streams to one build per publish`.
  - Result, 2026-12-24: it passed 10 times out of 10. With the sharing taken out of `Payloads`, one
    instance built the payload 100 times for its 100 streams, and the test failed.
- [x] **2. Run the load tests**
  - The three runs in the plan, with the results in the issue.
  - Done when: both criteria pass, or the issue says what still limits them.
  - Commit: `docs(CQR-281): record the load tests`.
  - Result, 2026-12-24: both criteria pass. The large publish storm, which they leave out, missed its
    limit by two publishes and passed when it ran again.

    | | Before | After |
    |---|---|---|
    | Streams told within 5 s, of 5,000 with 1,000 flags | 26% | 100% |
    | Last stream told after | 16.5 s | 0.94 s |
    | Payload reads answered, of 1,000 a second with 300 flags | 545 | 1,000 |
    | Their p95 | 4.1 s | 0.7 ms |
    | Publishes live in a minute during those reads | 1 of 60 | all |
    | Publishes live during 5,000 reads a second with 1,000 flags | 0 of 60 | 57 of 60 |

  - In the large storm no publish failed and no payload was stale, and the app answered 4,999 reads a
    second. The three missing publishes never started. The test has one publisher, and it was still
    busy with the publish before. Its first took 2.2 seconds, sign-in included, with the app near its
    2 CPUs. The test allows for one.
  - Then I ran every scenario at the large size with all ten branches of the set merged. Every check
    passed, and nothing was killed for memory. Five of these missed their limits before.

    | Scenario | Before | All ten merged |
    |---|---|---|
    | Payloads, of 5,000 a second | 337, p95 6.7 s | 5,000, p95 1.0 ms |
    | Evaluations, of 500 a second | 52, killed for memory 14 times | 500, p95 1.4 ms |
    | Streams told within 5 s, of 5,000 | 26%, the last after 16.5 s | 100%, the last after 0.94 s |
    | Publish storm | 0 of 60 live | 59 of 60 live |
    | Outage, p95 normal again after | 0.49 s, at 150 reads a second | 1.06 s, at 3,200 |
    | Slow webhook, deliveries missing | 16 of 60 | none, the slowest after 9.6 s |
    | Breaking point, payloads and evaluations a second | 300 and 130 | 6,400 and 2,880 |

  - The breaking point for payloads was 8,000, 7,200 and 6,400 a second in three runs. A read cost
    the app the same CPU in all of them, about 0.24 ms at 6,400 a second. So that's the spread of the
    test near the ceiling, and the docs give the range.
- [x] **3. Update `.specs/` to as-built (mandatory)**
  - The pages in the plan, for the whole set.
  - Commit: `docs(CQR-281): record the as-built state of the whole set`.
  - Result, 2026-12-25: with all ten branches merged locally, 574 tests pass and none is ignored,
    which is what the docs say. This branch alone has 565, and 6 ignored.
  - The known gaps have one more entry. Checkouts share Cargo's build folder, and a test run on this
    branch reported the merged tree's 574 tests until I marked the sources as changed.
- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `fix/keep-evaluations-from-killing-the-app`.
  - Move CQR-281 to In Review and link the PR.
  - Commit: `docs(CQR-281): hand off the cycle`.
  - Result, 2026-12-25: opened [#85](https://github.com/qreidt/rs-feature-flags/pull/85) against
    `fix/keep-evaluations-from-killing-the-app`. CQR-281 is In Review with the PR linked.
