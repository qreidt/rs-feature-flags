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

    The download is the `development` environment's. The ticket's 43 KB is from another one, whose
    flags have other rules.
- [x] **2. Leave the groups out on the server**
  - `groups_version` in the payload, the copy without groups, and `groups` in the query.
  - Done when: the tests in the plan pass, and SDK 0.3.1 evaluates the new fixture as the old one.
  - Commit: `feat(CQR-286): leave out saved groups an app already has`.
  - Result, 2026-12-26: 601 tests pass, 4 of them new. An app that names the current version gets the
    flags alone, plain and compressed, under the full payload's ETag. An empty, old or malformed
    version gets everything. A second server sends the same bytes as the one that built the payload,
    for both copies. SDK 0.3.1 gave the same answer for the old and the new fixture in 1,200 checks,
    240 users by 5 flags.
- [ ] **3. Name the groups in the SDK**
  - The client sends its version and keeps its groups when the answer has none. SDK 0.4.0.
  - Done when: the client's tests in the plan pass, and the client works against a running server.
  - Commit: `feat(CQR-286): keep saved groups between downloads in the sdk`.
- [ ] **4. Measure the change**
  - The same two large runs.
  - Done when: CQR-286 has the numbers from before and after.
  - Commit: `docs(CQR-286): record the load tests`.
- [ ] **5. Update `.specs/` to as-built (mandatory)**
  - The pages in the plan.
  - Commit: `docs(CQR-286): record the as-built groups version`.
- [ ] **6. Open the PR and update Linear**
  - One PR against `main`, with the results. CQR-286 moves to In Review with the PR linked.
  - Commit: `docs(CQR-286): hand off the cycle`.
