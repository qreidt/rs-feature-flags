# Tasks: Leave out saved groups an app already has

See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `feat/leave-out-saved-groups-an-app-already-has`, cut from `main`. One commit per task, with its
checkbox update in the same commit.

- [x] **1. Get the load tests ready, and measure today's code**
  - Readers with an ETag send the version of their groups. `--uuids` gives the group UUIDs. The two
    payload scenarios print what one app downloads.
  - Done when: both large runs of `--only payloads,publish-storm` on today's code are recorded here.
  - Commit: `test(CQR-286): have load test readers name their groups`.
  - Result, 2026-12-26: every check of both runs passes (`target/load/2026-12-26T05-37-30-906Z`, and
    `2026-12-26T05-40-24-797Z` with `--uuids`). Reads come at 5,000 a second for a minute.

    | | IDs like `user-1` | UUIDs |
    |---|---|---|
    | An app downloads, first and after a change to a flag | 40 KB, 40 KB | 225 KB, 225 KB |
    | Without publishes | 0.18 Gbit/s, p95 0.31 ms | 0.94 Gbit/s, p95 0.33 ms |
    | App | 0.49 CPU, 83 MiB at peak | 0.50 CPU, 91 MiB |
    | With a publish every second | 1.48 Gbit/s, p95 0.56 ms | 8.27 Gbit/s, p95 3.22 ms |
    | App | 0.57 CPU, 156 MiB at peak | 0.81 CPU, 174 MiB |

    The ticket measured 43 KB, 224 KB with UUIDs, and 20 KB without the IDs. I didn't look into why
    its flags compress a little less than these.
- [x] **2. Leave the groups out on the server**
  - `groups_version` in the payload, the copy without groups, and `groups` in the query.
  - Done when: the tests in the plan pass, and SDK 0.3.1 evaluates the new fixture as the old one.
  - Commit: `feat(CQR-286): leave out saved groups an app already has`.
  - Result, 2026-12-26: 601 tests pass, 4 of them new. An app that names the current version gets the
    flags alone, plain and compressed, under the full payload's ETag. An empty, old or malformed
    version gets everything. A second server sends the same bytes as the one that built the payload,
    for both copies. SDK 0.3.1 gave the same answer for the old and the new fixture in 1,200 checks,
    240 users by 5 flags.
- [x] **3. Name the groups in the SDK**
  - The client sends its version and keeps its groups when the answer has none. SDK 0.4.0.
  - Done when: the client's tests in the plan pass, and the client works against a running server.
  - Commit: `feat(CQR-286): keep saved groups between downloads in the sdk`.
  - Result, 2026-12-26: 503 tests pass in TypeScript, 6 of them new. I also ran three listening clients
    against release builds, with UUIDs in the group: this SDK, SDK 0.3.1, and this SDK on a server from
    before the change. They gave the same answers in 6,000 checks after each step, 1,000 flags by 6
    users. The servers shared a database and Redis, as during a deploy, and logged no error.

    | Downloaded, in one request each | SDK 0.4.0 | SDK 0.3.1 | SDK 0.4.0, older server |
    |---|---|---|---|
    | First load | 225 KB | 225 KB | 225 KB |
    | A flag changed | 15 KB | 225 KB | 225 KB |
    | The group changed, to two IDs | 15 KB, with the groups | 15 KB | 15 KB |
- [x] **4. Measure the change**
  - The same two large runs.
  - Done when: CQR-286 has the numbers from before and after.
  - Commit: `docs(CQR-286): record the load tests`.
  - Result, 2026-12-26: `target/load/2026-12-26T05-50-40-299Z`, and `2026-12-26T05-53-31-141Z` with
    `--uuids`. Task 1 has "before". Reads come at 5,000 a second for a minute, and a tenth of them are
    first loads, which still get everything.

    | | `user-1`, before | after | UUIDs, before | after |
    |---|---|---|---|---|
    | An app downloads after a change to a flag | 40 KB | 15 KB | 225 KB | 15 KB |
    | With a publish every second | 1.48 Gbit/s | 0.66 Gbit/s | 8.27 Gbit/s | 1.43 Gbit/s |
    | p95 | 0.56 ms | 0.37 ms | 3.22 ms | 0.39 ms |
    | App | 0.57 CPU, 156 MiB | 0.61 CPU, 173 MiB | 0.81 CPU, 174 MiB | 0.64 CPU, 188 MiB |
    | Without publishes | 0.18 Gbit/s | 0.18 Gbit/s | 0.94 Gbit/s | 0.94 Gbit/s |
    | p95 | 0.31 ms | 0.35 ms | 0.33 ms | 0.35 ms |
    | App | 0.49 CPU, 83 MiB | 0.56 CPU, 108 MiB | 0.50 CPU, 91 MiB | 0.57 CPU, 121 MiB |

    With UUIDs, one publish sends 5,000 listening apps about 76 MB instead of 1.15 GB. The second copy
    costs 14 to 30 MiB at peak.

    Every check passed but one. In the first run with `user-1`, 57 publishes went live, and the check
    wants 59. No publish failed. One draft took 2 seconds to save, and k6 has a single publisher, so it
    skipped the next ones. A repeat had 58 and another 59. I then ran the old and the new code in turn,
    twice each, with PostgreSQL's slow query log on. All four passed, with 59 or 60 publishes. All four
    also had a stall of about a second or more, 1.3 and 1.7 seconds on the old code and 0.9 and 1.5 on
    the new, and each was a `COMMIT` waiting for this machine's disk.
- [x] **5. Update `.specs/` to as-built (mandatory)**
  - The pages in the plan.
  - Commit: `docs(CQR-286): record the as-built groups version`.
  - Result, 2026-12-26: `architecture.md` has a section for this ticket, the new test counts and two
    known gaps, and `product.md` says what an app downloads. #87 is recorded as merged. The plan has its
    as-built deltas.
- [x] **6. Open the PR and update Linear**
  - One PR against `main`, with the results. CQR-286 moves to In Review with the PR linked.
  - Commit: `docs(CQR-286): hand off the cycle`.
  - Result, 2026-12-26: opened [#88](https://github.com/qreidt/rs-feature-flags/pull/88) against
    `main`. CQR-286 is In Review with the PR linked and the results in a comment.
