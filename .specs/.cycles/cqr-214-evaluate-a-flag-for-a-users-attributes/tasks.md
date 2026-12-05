# Tasks: Evaluate a flag for a user's attributes

CQR-214. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/evaluate-a-flag-for-a-users-attributes`, cut from
`feat/add-the-targeting-rules-table-and-targeting-rule-model`. One commit per task, with
its checkbox update in the same commit.

- [x] **1. Add `evaluate` and its fixture**
  - Move CQR-214 to In Progress in Linear when this task starts.
  - Write `tests/fixtures/evaluation-cases.json` and `tests/evaluation.rs` per
    approach 4, and see them fail.
  - Add `src/evaluation.rs` per approaches 1 to 3 and declare it in `src/lib.rs`.
  - Done when: every case passes, and `cargo test`, `cargo clippy --all-targets`,
    `cargo fmt --check` and `npm run check` pass.
  - Commit: `feat(CQR-214): evaluate a flag for a user's attributes`.
  - Result, 2026-12-05: CQR-214 moved to In Progress. The fixture has 50 cases. Against
    a stub that always served the default, 21 failed, which showed the runner reports
    each failure by name. `src/evaluation.rs` is as planned. `#[serde(flatten)]` with the tagged `Reason`
    serializes flat, so the first risk didn't happen. The second did: `vp check`
    flagged the hand-written fixture, and `vp fmt` reformatted it to 950 lines. `cargo test` passes 94. `clippy`,
    `fmt --check` and `npm run check` are clean.

- [x] **2. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`.
  - Commit: `docs(CQR-214): record the as-built evaluation`.
  - Result, 2026-12-05: `architecture.md` gains `src/evaluation.rs` in the layout, an
    Evaluation section and the 94-test count. `product.md` describes evaluation under
    feature 3 and adds Evaluation to the glossary. `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md` record the cycle.

- [x] **3. Open the PR and update Linear**
  - Push the branch and open a PR against
    `feat/add-the-targeting-rules-table-and-targeting-rule-model`.
  - Move CQR-214 to In Review and link the PR.
  - Commit: `docs(CQR-214): hand off the cycle`.
  - Result, 2026-12-05: pushed and opened
    [PR #12](https://github.com/qreidt/rs-feature-flags/pull/12) against the CQR-213
    branch. CQR-214 is In Review with the PR linked. CQR-215 cuts its branch from this
    one.
