# Tasks: Evaluate a flag for a user's attributes

CQR-214. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/evaluate-a-flag-for-a-users-attributes`, cut from
`feat/add-the-targeting-rules-table-and-targeting-rule-model`. One commit per task, with
its checkbox update in the same commit.

- [ ] **1. Add `evaluate` and its fixture**
  - Move CQR-214 to In Progress in Linear when this task starts.
  - Write `tests/fixtures/evaluation-cases.json` and `tests/evaluation.rs` per
    approach 4, and see them fail.
  - Add `src/evaluation.rs` per approaches 1 to 3 and declare it in `src/lib.rs`.
  - Done when: every case passes, and `cargo test`, `cargo clippy --all-targets`,
    `cargo fmt --check` and `npm run check` pass.
  - Commit: `feat(CQR-214): evaluate a flag for a user's attributes`.

- [ ] **2. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`.
  - Commit: `docs(CQR-214): record the as-built evaluation`.

- [ ] **3. Open the PR and update Linear**
  - Push the branch and open a PR against
    `feat/add-the-targeting-rules-table-and-targeting-rule-model`.
  - Move CQR-214 to In Review and link the PR.
  - Commit: `docs(CQR-214): hand off the cycle`.
