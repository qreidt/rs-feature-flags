# Tasks: Port saved groups to the TypeScript SDK

CQR-254. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/evaluate-saved-groups-in-the-sdk`, cut from
`feat/use-saved-groups-in-rules`. One commit per task, with its checkbox update in the
same commit.

- [ ] **1. Evaluate saved groups in the SDK**
  - Move CQR-254 to In Progress in Linear when this task starts.
  - Remove the skip, add the plan's tests and see them fail.
  - Port the operators and types, pass the client's groups, and move the package to
    0.2.0, per the approach.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-254): evaluate saved groups in the SDK`.

- [ ] **2. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`.
  - Commit: `docs(CQR-254): record the as-built SDK groups`.

- [ ] **3. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/use-saved-groups-in-rules`, stacked on
    #52.
  - Move CQR-254 to In Review and link the PR.
  - Commit: `docs(CQR-254): hand off the cycle`.
