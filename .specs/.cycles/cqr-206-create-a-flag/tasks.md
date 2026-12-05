# Tasks: Create a flag

CQR-206. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/create-a-flag`, stacked on `feat/show-a-flag`. One commit per task, with
its checkbox update in the same commit.

- [x] **1. Store new flags**
  - Move CQR-206 to In Progress in Linear when this task starts.
  - Add `ValueType::expected`, `NewFlag`, `flags::create`, `flags::store` and the
    routes, per approaches 1 and 2.
  - Add `Flags/Create.tsx` with its heading only, since the tests' `component(..)`
    check needs the file, then the tests of approach 4.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-206): store new flags`.
  - Result, 2026-12-05: CQR-206 moved to In Progress. The sketches compiled as written,
    `create!(Flag { default_value, ..&input })` included. `/flags/create` wins over
    `/flags/{flag}` with no extra work, and empty inputs arrive as `null`, so an empty
    description saves as `NULL` and an empty string default saves as `""`. The
    duplicate-key message is the framework's "has already been taken".
    `tests/flags.rs` gains 7 tests, 18 in all. `cargo test` passes 44 and
    `fmt --check` is clean. `clippy` flagged one needless borrow in the new tests, fixed
    in task 2's commit.

- [x] **2. Build the create form**
  - Finish `Flags/Create.tsx` and `DefaultValueInput`, per approach 3, and add the
    empty state's action.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-206): build the create form`.
  - Result, 2026-12-05: `Flags/Create.tsx` and `DefaultValueInput` as planned. Catalyst's
    `Switch` has no `invalid` prop, so a boolean error shows only as the message. The
    flag page and the form share a new `BackLink`, and the list's empty state gets a
    "Create flag" action. All seven gates pass: `cargo test` 44, `npm test` 15, and
    `clippy`, `fmt --check`, `types:check`, `check` and `build` clean.

- [ ] **3. Check it in a browser**
  - Walk through approach 5.
  - Record anything that differs from the plan as an as-built note in `plan.md`.
  - Commit: `docs(CQR-206): record the browser check`.

- [ ] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `features/admin-ui/README.md`, `roadmap.md`, `.specs/README.md`
    and `.cycles/README.md`.
  - Commit: `docs(CQR-206): record the as-built create form`.

- [ ] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/show-a-flag`.
  - Move CQR-206 to In Review and link the PR.
  - Commit: `docs(CQR-206): hand off the cycle`.
