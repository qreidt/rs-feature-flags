# Tasks: Keep too many evaluations from killing the app

See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `fix/keep-evaluations-from-killing-the-app`, cut from `fix/keep-the-payload-in-memory`. One
commit per task, with its checkbox update in the same commit.

- [x] **1. Evaluate from the payload in memory**
  - `ServedPayload` keeps its `Payload`, and `evaluations::store` reads it from `Payloads`.
  - Done when: the new test passes, and the 13 others still do.
  - Commit: `feat(CQR-280): evaluate from the payload in memory`.
  - Result, 2026-12-24: 563 tests pass and 6 stay ignored. The new test failed before the change, since
    the answer had a flag that the app hadn't been told about.
- [x] **2. Cap the evaluations that run at once**
  - The semaphore, the middleware before the guard, and the 503.
  - Done when: a request past the limit gets the 503, and one after it goes through.
  - Commit: `feat(CQR-280): refuse evaluations past what the app can run`.
  - Result, 2026-12-24: 565 tests pass and 6 stay ignored. Without the middleware the new test gets a
    200 instead of the 503. The limit is 100 for now, and task 3 measures it.
- [x] **3. Run the load tests and set the limit**
  - The three runs in the plan, with the numbers in the issue.
  - Done when: no run has a memory kill, and a run past the limit still answers what the app can.
  - Commit: `docs(CQR-280): record the load tests`, with the limit if it changes.
  - Result, 2026-12-24: `--only evaluations` passes and `--only breaking-point` holds 2,400 a second,
    with no memory kill in any run. All have 1,000 flags, the app at 2 CPUs and 1 GiB, and PostgreSQL
    at 2 CPUs and 2 GiB.

    | | Before | After |
    |---|---|---|
    | Most evaluations a second within the limits | 120 to 130 | 2,400 |
    | Answered, of 500 a second | 52 | 500 |
    | Their p95 | 2.7 s | 1.2 ms |
    | App memory at peak | 1,022 MiB | 82 MiB |
    | Times killed for memory | 14 | 0 |

    Then I asked for 5,000 a second, which is past what the app can do, with the limit and without it:

    | | At most 100 at once | No limit |
    |---|---|---|
    | Answered a second | 3,293 | 3,139 |
    | Refused with the 503 | 34% | none |
    | p95 | 39 ms | 861 ms |
    | App memory at peak | 92 MiB | 200 MiB |

  - Evaluating from memory is what stops the kills here. The limit is what keeps the answers fast, and
    it keeps the memory from growing with the callers. The load generator stops at 2,000 callers.
  - The limit stays at 100. A full house takes about 40 ms of the 250 with 1,000 flags, which leaves
    room for more flags or a slower machine.
- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, per the plan.
  - Commit: `docs(CQR-280): record the as-built evaluations`.
  - Result, 2026-12-24: `architecture.md` has a section for this cycle, and the older sections about
    evaluations say what changed. `product.md` mentions the 503.
- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `fix/keep-the-payload-in-memory`.
  - Move CQR-280 to In Review and link the PR.
  - Commit: `docs(CQR-280): hand off the cycle`.
  - Result, 2026-12-24: opened [#84](https://github.com/qreidt/rs-feature-flags/pull/84) against
    `fix/keep-the-payload-in-memory`. CQR-280 is In Review with the PR linked.
