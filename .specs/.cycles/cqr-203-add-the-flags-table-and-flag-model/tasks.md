# Tasks: The flags table and the Flag model

CQR-203. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/add-the-flags-table-and-flag-model`. One commit per task, with its
checkbox update in the same commit.

- [x] **1. Add the flags table and the Flag model**
  - Move CQR-203 to In Progress in Linear when this task starts.
  - Generate the migration and fill it per approach 1.
  - Add `src/models/flag.rs` with `Flag`, `ValueType` and `FlagFactory`, per approaches
    2 and 4, and re-export them.
  - Add `tests/flags.rs` with the factory and unique-key rows of approach 5.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-203): add the flags table and Flag model`.
  - Result, 2026-12-05: CQR-203 moved to In Progress. The migration is
    `2026_12_05_035317_create_flags_table.rs`. The model and enum compiled as sketched.
    A factory with states is created with `Flag::factory().string().create()`, not
    `create!(..)`, which takes only a factory followed by column overrides. `cargo test`
    passes 28, 2 of them in `tests/flags.rs`. `clippy` and `fmt` are clean.

- [x] **2. Parse submitted values by type**
  - Add `ValueType::parse`, per approach 3.
  - Add the parse table to `tests/flags.rs`.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-203): parse submitted values by type`.
  - Result, 2026-12-05: `parse` compiled as sketched. The table has 10 accepted and 9
    rejected rows, a plain `#[test]` since it needs no application. `" 42 "` parses to
    the integer `42`, `"NaN"` and `"1e400"` fail, and the empty string fails for
    boolean, number and json. `cargo test` passes 29. `clippy` and `fmt --check` are
    clean.

- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`: the `flags` table and `Flag` under Data, and the test count.
  - `roadmap.md`: list the five feature 1 tickets, CQR-203 to CQR-207, and mark CQR-203
    in review.
  - `.specs/README.md`: refresh the current status.
  - `.cycles/README.md`: add this cycle.
  - `plan.md`: record each as-built delta.
  - Commit: `docs(CQR-203): record the as-built flags table`.
  - Result, 2026-12-05: all five updated. The roadmap has a new "Feature 1 in v1 · Core"
    table. The frontend gates pass too, unchanged: `types:check`, `check`, `npm test`
    (15) and `build`.

- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-203 to In Review and link the PR.
  - Record the PR here.
  - Commit: `docs(CQR-203): hand off the cycle`.
  - Result, 2026-12-05: pushed and opened
    [PR #1](https://github.com/qreidt/rs-feature-flags/pull/1) against `main`. CQR-203
    moved to In Review with the PR linked. Merging is the user's call. CQR-204's branch
    is cut from this one.
