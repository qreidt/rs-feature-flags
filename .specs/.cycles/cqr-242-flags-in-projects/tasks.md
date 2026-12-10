# Tasks: Put flags in projects and filter the flags list

CQR-242. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/flags-in-projects`, cut from `feat/manage-projects`. One commit per
task, with its checkbox update in the same commit.

- [x] **1. Choose a flag's project**
  - Move CQR-242 to In Progress in Linear when this task starts.
  - Write the tests for the forms' `projects`, saving with a project or none,
    changing it on edit, an unknown project, and the flag page's project, and see them
    fail.
  - Add `project_id` to `NewFlag` and `EditFlag`, `projects` to `create` and `edit`,
    `Flag::project` to `show`, the select on both forms and the project line on the
    flag page, per approach 1.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-242): choose a flag's project`.
  - Result, 2026-12-09: CQR-242 moved to In Progress. Five new tests in
    `tests/flags.rs` failed first, then passed: both forms list projects by name, a
    flag saves with a project and with an empty value as none, an edit moves it to
    another project and then out, an unknown id is "Choose a project from the list."
    on create and edit with nothing saved or changed, and the flag page carries
    `flag.project`, null with none. The plan's first risk didn't happen: an empty
    value reaches `Option<u64>` as `None`. One addition: the select is a shared
    `components/project-select.tsx`, beside `default-value-input.tsx`, since both
    forms use it. `Flag` in TypeScript gains `project_id` and an optional `project`,
    and the `flag-environments` test fixture its `project_id: null`. `cargo test`
    passes 312, 5 new; `clippy`, `fmt --check`, `types:check` and `check` are clean.
    The browser check comes with task 2.

- [ ] **2. Filter the flags list by project**
  - Write the tests for the filter, an unknown key, page 2 keeping the filter, and
    `none` as a reserved project key, and see them fail.
  - Add `FlagFilter`, the filtered `index`, the filter select, the Project column and
    the filtered empty states, and reserve `none`, per approach 2.
  - Check in the built-in browser as the seeded admin and viewer, at 375 px and
    1280 px, light and dark: put a flag in `checkout` and take it out, filter by each
    option, open `/flags?project=nope`, and follow the project link from a flag page
    and the count from `/projects`.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-242): filter the flags list by project`.

- [ ] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-242): record the as-built project filter`.

- [ ] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/manage-projects`, stacked on #39.
  - Move CQR-242 to In Review and link the PR.
  - Commit: `docs(CQR-242): hand off the cycle`.
