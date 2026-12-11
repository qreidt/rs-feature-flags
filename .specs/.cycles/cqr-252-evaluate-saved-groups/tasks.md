# Tasks: Evaluate rules that use saved groups

CQR-252. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/evaluate-saved-groups`, cut from `feat/manage-saved-groups`. One commit
per task, with its checkbox update in the same commit.

- [x] **1. Evaluate the group operators**
  - Move CQR-252 to In Progress in Linear when this task starts.
  - Add the fixture cases and the other tests of approach 1 and see them fail.
  - Add the four operators, `GroupDefinition`, `SavedGroups` and the third input, per
    approach 1. Callers pass no groups until task 2. Skip the group cases in the SDK's
    test until CQR-254.
  - Done when: the Rust gates and `npm test` pass.
  - Commit: `feat(CQR-252): evaluate the group operators`.
  - Result: `Operator::GROUPS` and `names_a_group`, which `SavedGroup::uses` now reads;
    `GroupDefinition` and `SavedGroups`; `evaluate`'s third input, with the condition
    group's conditions checked against no groups. 25 fixture cases, 90 in all, pass in
    `cargo test`; `sdk/src/evaluate.test.ts` skips them until CQR-254. The CQR-251 tests
    now write group rules through the model. A group's conditions refuse the four
    operators. fmt clean, clippy 0, cargo test 410 passed (2 new tests, plus the new
    fixture cases), npm test 217 in the repo.

- [ ] **2. Send the groups rules use**
  - Write the payload, API and Test attributes tests of the plan and see them fail.
  - Add `flag_definitions::saved_groups`, the payload's `saved_groups`, the groups in
    both evaluation endpoints, the group listeners and the payload fixture's groups,
    per approaches 2 and 3.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-252): send the groups rules use`.

- [ ] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`.
  - Commit: `docs(CQR-252): record the as-built group evaluation`.

- [ ] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/manage-saved-groups`, stacked on #50.
  - Move CQR-252 to In Review and link the PR.
  - Commit: `docs(CQR-252): hand off the cycle`.
