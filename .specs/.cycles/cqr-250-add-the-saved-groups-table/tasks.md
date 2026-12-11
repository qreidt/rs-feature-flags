# Tasks: Add the saved_groups table and SavedGroup model

CQR-250. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/add-the-saved-groups-table`, cut from `main`. One commit per task, with
its checkbox update in the same commit.

- [x] **1. Store saved groups**
  - Move CQR-250 to In Progress in Linear when this task starts.
  - Write the model tests of approach 4, all but the seeder one, and see them fail.
  - Add the migration, `SavedGroup`, `GroupKind`, the factory and the policy, per
    approaches 1 and 2. Run the migration locally.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-250): store saved groups`.
  - Result, 2026-12-10: CQR-250 moved to In Progress. Four tests in
    `tests/saved_groups.rs` failed first, to compile, then passed: the factory's slug
    key and three IDs on `id`, unique keys, an ID group on `account_id` loading and
    serializing as `"kind": "ids"`, and a condition group loading its `Condition` and
    serializing as `"kind": "conditions"` with `"ids": []`. Built as planned; the
    `#[default]` risk didn't happen, and the factory names neither list it doesn't
    use. The factory's IDs are three consecutive `u_` numbers, so they never repeat.
    The migration ran locally. `cargo test` passes 393, 4 new; `clippy` and
    `fmt --check` are clean.

- [x] **2. Seed the example groups**
  - Write the seeder test and see it fail.
  - Add the `saved_groups` seeder, per approach 3, and run it locally.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-250): seed the example groups`.
  - Result, 2026-12-10: the seeder test failed first, to compile, since
    `seeders::saved_groups` didn't exist, then passed: `beta-testers` holds `u_1` to
    `u_5` on `id`, and `internal-staff` the one `email` contains `@example.com`
    condition. Each group also has a one-line description. `database` runs the seeder
    after `projects`. Locally, `db:seed saved_groups` added both. The dev server holds
    `target/debug`'s binary open on Windows, so the gates build into `target/claude`.
    Gates: `cargo test` 394 (5 new in all), `clippy` and `fmt --check` clean,
    `types:check`, `check`, `npm test` and `build` pass. `npm test` ran 598, the
    repo's 202 plus the `.claude/worktrees/` copies'.

- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`.
  - Record features 7 and 8 as merged, PR #42 and PRs #43 to #48, in the roadmap and
    the README's status.
  - Commit: `docs(CQR-250): record the as-built saved groups table`.
  - Result, 2026-12-10: `architecture.md` has a CQR-250 block under Data and the 5
    tests in the `cargo test` row, 394 in all. `product.md` and the README's status
    say a group is stored with no page yet. `roadmap.md` marks features 7 and 8 done,
    #42 and #43 to #48, in the summary, the milestone row and both tables, and adds a
    feature 9 table with CQR-250 built. The README marks both features done, adds
    the Revisions and Audit Log and Saved Groups specs to its sources, and moves the
    build status to this branch. `.cycles/README.md` notes the merges and adds this
    cycle. No `features/admin-ui/README.md` change: no page moved.

- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-250 to In Review and link the PR.
  - Commit: `docs(CQR-250): hand off the cycle`.
  - Result, 2026-12-10: pushed `feat/add-the-saved-groups-table` and opened
    [PR #49](https://github.com/qreidt/rs-feature-flags/pull/49) against `main`.
    CQR-250 is In Review with the PR linked. `roadmap.md` and `.cycles/README.md` name
    the PR.
