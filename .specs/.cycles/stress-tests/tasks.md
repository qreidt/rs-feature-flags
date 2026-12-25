# Tasks: Test how the app behaves under stress

See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `feat/stress-tests`, cut from `main`. One commit per task, with its checkbox update in the
same commit. Commits use `stress-tests` as their scope.

- [x] **1. Race drafts and publishing**
  - Add `concurrent()` to `src/testing.rs`, and tests 1 to 9 to `tests/concurrency.rs`.
  - Done when: the tests give the same answer 10 times in a row.
  - Commit: `test(stress-tests): race drafts and publishing`.
  - Result, 2026-12-24: 12 tests, 8 passing and 4 failing the same way in 10 runs of 10. The four
    are ignored with their reason. B1 and B3 are confirmed. Two bugs weren't in the plan: a
    publish's audit event and webhooks leave out a change that landed while it waited for the
    flag, and creating one key twice at once answers the second request with a 500.
  - As-built: tests 3 and 5 are two tests each, one per order of arrival. `concurrent()` returns
    the builder, so a test can lower its pool, and each test starts with `migrate_fresh`, since a
    boot hook can't run a console command.
- [x] **2. Race access and SDK reads**
  - Add tests 10 to 17.
  - Done when: the tests give the same answer 10 times in a row.
  - Commit: `test(stress-tests): race access and sdk reads`.
  - Result, 2026-12-24: 8 tests, 5 passing and 3 failing the same way in 10 runs of 10, which makes
    20 tests in the file and 7 ignored. B2, B4 and B5 are confirmed: 50 of 50 guesses at once
    reached the password check, 100 readers built one payload 100 times, and one email got two
    pending invitations.
  - Every ignored test passes with a small fix for its bug, tried on a copy and reverted. Those
    fixes break no other test except the wording of the sign-in lockout.
- [x] **3. File the confirmed bugs**
  - One Linear issue with a section per bug, and its number in each `#[ignore]`.
  - Done when: `cargo test --test concurrency` passes, and `-- --ignored` fails only for the bugs
    in the issue.
  - Commit: `test(stress-tests): name the issue behind each ignored test`.
  - Result, 2026-12-24: [CQR-272](https://linear.app/cqr/issue/CQR-272), seven bugs with their
    cause, fix and test. 13 tests pass and 7 are ignored.
- [x] **4. Build and start the app under fixed limits**
  - Add the container build, the `load` seeder and `run.mjs`.
  - Done when: the limits read back from inside each container match the flags.
  - Commit: `test(stress-tests): run a release build under fixed limits`.
  - Result, 2026-12-24: `podman` enforces them. Read inside: app 2 CPUs and 1,024 MiB, database 2
    CPUs and 2,048 MiB, worker 0.5 CPUs and 256 MiB. In production the app answers only its
    `APP_URL` host and subdomains, so the instances are `app-1.localhost` and `app-2.localhost`.
- [x] **5. Add the load scenarios and run them**
  - Done when: `node tests/load/run.mjs --smoke` runs every scenario, and the Large results are
    below.
  - Commit: `test(stress-tests): load the app at the large profile`.
  - Result, 2026-12-24: every scenario ran twice at the Large load, with matching results, but the
    slow webhook, which the first run's scripts broke. Five of the six with limits fail. The
    numbers below are from the second run.

    | Scenario | Large load | Verdict |
    |---|---|---|
    | Payloads, 5,000/s | answered 338/s, p95 6.7 s, no errors | fails |
    | Evaluations, 500/s | answered 53/s, app killed for memory 14 times | fails |
    | Streams, 5,000 | all opened, 25% told of a publish within 5 s, the last after 16.6 s | fails |
    | Publish storm | one of 60 publishes went live, no payload stale | fails |
    | Outage | p95 normal after 0.95 s, no request lost to the restart | passes |
    | Slow webhook | slowest delivery 179 s, 16 of 60 not there after 3 minutes | fails |
    | Breaking point | 300 payloads/s, 120 evaluations/s, the same in both runs | no limit |

    During the outage itself, 2% of requests hit k6's 10 second timeout. No limit covers that.
  - At 150 payloads/s, 60 evaluations/s and 1,000 streams, with 10 webhook jobs at once, payloads,
    evaluations, streams, the publish storm and the slow webhook all pass.
  - The app's CPU is the limit, not the load generator: a payload read costs about 6 ms of it, 304s
    included, so 2 CPUs give about 320 a second.
  - As-built: one k6 script, `load.js`, takes the rates, in place of the plan's three. The webhook
    receiver and the browser-like admin have their own files. The first run found four mistakes in
    the scripts, all fixed before the second. The memory kills, the late streams and the slow
    webhook are CQR-272's sections 8 to 10.
- [x] **6. Record it in the specs**
  - `AGENTS.md` gets the commands, `.specs/architecture.md` the gates and the known gaps.
  - Commit: `docs(stress-tests): record the stress tests`.
  - Result, 2026-12-24: the full suite passes, 549 tests with 7 ignored, and so do the frontend's
    checks.
- [x] **7. Compare three sizes, and record CPU and memory over time**
  - Add `--size small|medium|large`, and save each container's CPU and memory every second.
  - Done when: each size has a complete run with the readings in `usage.<container>.series`.
  - Commit: `test(stress-tests): compare three sizes second by second`.
  - Result, 2026-12-24: one complete run per size with the readings. Of the six scenarios with
    limits, small fails one, medium three and large five.

    | Scenario | Small, 100 flags | Medium, 300 flags | Large, 1,000 flags |
    |---|---|---|---|
    | Payloads | 100 of 100/s, p95 4.6 ms | fails: 545 of 1,000/s, p95 4.1 s | fails: 337 of 5,000/s, p95 6.7 s |
    | Evaluations | 20 of 20/s, p95 7 ms | 100 of 100/s, p95 12 ms | fails: 52 of 500/s, killed for memory 14 times |
    | Streams told within 5 s | 200 of 200 | 1,000 of 1,000 | fails: 26% of 5,000, the last after 16.5 s |
    | Publish storm | 60 of 60 live | fails: 1 of 60 live | fails: 0 of 60 live |
    | Outage | normal after 0.27 s, none lost | normal after 0.49 s, none lost | normal after 0.49 s, none lost |
    | Slow webhook | fails: 180 s, 16 of 60 missing | fails: 178 s, 16 of 60 missing | fails: 178 s, 16 of 60 missing |
    | Breaking point, payloads and evaluations a second | 600 and 560 | 500 and 320 | 300 and 130 |

  - Task 5 read the evaluations' failure as running out of memory. The readings show that the app
    and the database both reach their 2 CPUs within 3 seconds. The waiting requests then fill the
    memory, so the CPU is the first limit there too.
  - A payload read costs the app 3.0 ms of CPU with 100 flags, 3.7 with 300 and 6.1 with 1,000. So
    about 2.7 ms of it doesn't depend on the flags, and caching the payload in memory may not save
    that part.
  - The first small run held 260 evaluations a second while the machine was busy with other work.
    On an idle machine the small size held 560, and 600 when only the breaking point ran again.
    The large size held 300 payloads and 120 to 130 evaluations in all three of its runs.
