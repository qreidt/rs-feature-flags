# Tasks: Leave out saved groups an app already has

See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `feat/leave-out-saved-groups-an-app-already-has`, cut from `main`. One commit per task, with its
checkbox update in the same commit.

- [ ] **1. Get the load tests ready, and measure today's code**
  - Readers with an ETag send the version of their groups. `--uuids` gives the group UUIDs. The two
    payload scenarios print what one app downloads.
  - Done when: both large runs of `--only payloads,publish-storm` on today's code are recorded here.
  - Commit: `test(CQR-286): have load test readers name their groups`.
- [ ] **2. Leave the groups out on the server**
  - `groups_version` in the payload, the copy without groups, and `groups` in the query.
  - Done when: the tests in the plan pass, and SDK 0.3.1 evaluates the new fixture as the old one.
  - Commit: `feat(CQR-286): leave out saved groups an app already has`.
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
