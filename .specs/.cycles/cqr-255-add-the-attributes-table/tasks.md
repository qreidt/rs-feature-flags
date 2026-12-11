# Tasks: Add the attributes table and Attribute model

CQR-255. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/add-the-attributes-table`, cut from `main`. One commit per task, with its
checkbox update in the same commit.

- [x] **1. Store attributes**
  - Move CQR-255 to In Progress in Linear when this task starts.
  - Write the model tests of approach 4, all but the seeder one, and see them fail.
  - Add the migration, `Attribute`, `DataType`, the factory and the policy, per
    approaches 1 and 2. Run the migration locally.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-255): store attributes`.
  - Result, 2026-12-11: CQR-255 moved to In Progress. Six tests in
    `tests/attributes.rs` failed first, to compile, then passed: the factory's slug key
    as a plain string, unique keys, `account.plan` saving, all four types loading and
    serializing in snake case, an enum's values kept in order, and the identifier and
    archived flags. One more than planned: the last one checks the two states step 2
    and 3 lean on. Built as planned; the `Enum` variant risk didn't happen. The
    migration ran locally. `cargo test` passes 427, 6 new; `clippy` and `fmt --check`
    are clean.

- [x] **2. Seed the example attributes**
  - Write the seeder test and see it fail.
  - Add the `attributes` seeder, per approach 3, and run it locally.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-255): seed the example attributes`.
  - Result, 2026-12-11: the seeder test failed first, to compile, since
    `seeders::attributes` didn't exist, then passed: `id`, `email`, `country`, `plan`
    and `age` in that order with their types, `plan` holding `free`, `pro` and
    `enterprise`, `id` the only identifier and none archived. Each has a one-line
    description. `database` runs the seeder after `saved_groups`. Locally,
    `db:seed attributes` added all five. Gates, built into `target/claude`:
    `cargo test` 428 (7 new in all), `clippy` and `fmt --check` clean, `types:check`,
    `check`, `npm test` (656, worktree copies included) and `build` pass.

- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`.
  - Record feature 9 as merged, PRs #49 to #53, in the roadmap and the README's status.
  - Commit: `docs(CQR-255): record the as-built attributes table`.
  - Result, 2026-12-11: `architecture.md` has a CQR-255 block at the end of Data and
    the 7 tests in the `cargo test` row, 428 in all. `product.md` and the README's
    status say an attribute is stored with no page yet. `roadmap.md` marks feature 9
    done, #49 to #53, in the summary, the milestone row and its table, and adds a
    feature 10 table with CQR-255 built. The README marks feature 9 done, adds the
    Attribute Schema spec to its sources, and moves the build status to this branch.
    `.cycles/README.md` notes the merges and adds this cycle. No
    `features/admin-ui/README.md` change: no page moved.

- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-255 to In Review and link the PR.
  - Commit: `docs(CQR-255): hand off the cycle`.
  - Result, 2026-12-11: pushed `feat/add-the-attributes-table` and opened
    [PR #54](https://github.com/qreidt/rs-feature-flags/pull/54) against `main`.
    CQR-255 is In Review with the PR linked. `roadmap.md` and `.cycles/README.md` name
    the PR.
