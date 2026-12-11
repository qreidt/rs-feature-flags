# Tasks: Port saved groups to the TypeScript SDK

CQR-254. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/evaluate-saved-groups-in-the-sdk`, cut from
`feat/use-saved-groups-in-rules`. One commit per task, with its checkbox update in the
same commit.

- [x] **1. Evaluate saved groups in the SDK**
  - Move CQR-254 to In Progress in Linear when this task starts.
  - Remove the skip, add the plan's tests and see them fail.
  - Port the operators and types, pass the client's groups, and move the package to
    0.2.0, per the approach.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-254): evaluate saved groups in the SDK`.
  - Result: the four operators, `SavedGroup` and `SavedGroups`, `evaluate`'s
    `savedGroups = {}`, own keys only, and an ID set built once per list in a
    `WeakMap`. The client passes `payload.saved_groups ?? {}`; `index.ts` exports both
    types; the package is 0.2.0. The skip is gone: 25 group cases, 3 prototype keys and
    2 client tests, 30 new, 260 Vitest rows in the repo. The SDK's `tsc` build is clean.
    All seven gates pass: cargo test 421, npm test 260 in the repo.

- [x] **2. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`.
  - Commit: `docs(CQR-254): record the as-built SDK groups`.
  - Result: `architecture.md` gains an Implemented (CQR-254) block after the client's,
    the stack table reads 0.2.0, and the npm row reads 90 SDK cases and 260 in all.
    `product.md` item 9, `roadmap.md`'s paragraph and row (PR #53), `.specs/README.md`,
    now with feature 9 in review and 7 features left, and the `.cycles/README.md` entry
    follow.

- [x] **3. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/use-saved-groups-in-rules`, stacked on
    #52.
  - Move CQR-254 to In Review and link the PR.
  - Commit: `docs(CQR-254): hand off the cycle`.
  - Result: PR [#53](https://github.com/qreidt/rs-feature-flags/pull/53) against
    `feat/use-saved-groups-in-rules`, stacked on #52. CQR-254 is In Review with the PR
    linked. No checks had reported when it opened.
