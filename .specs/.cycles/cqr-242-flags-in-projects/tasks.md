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

- [x] **2. Filter the flags list by project**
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
  - Result, 2026-12-09: three new tests in `tests/flags.rs` failed first, then
    passed: the list unfiltered, for `checkout` and for `none`, with `projects` by
    name and `filter`; `?project=nope` lists nothing and echoes the key; and 51
    `checkout` flags give a page-2 link holding `project=checkout`. `tests/projects.rs`
    adds `none` as a bad key and the new message; its red wasn't seen, since that run
    stopped at the flags failures. The plan's second risk didn't happen: `has_where`
    takes the `BelongsTo`. Built as planned, with two UI details: an unknown key stays
    in the filter as a hidden option rather than reading "All projects", and each
    filtered empty state offers "Show all flags" (or Create flag, for a known project,
    to those who can). Browser, as the seeded admin: the filter's Checkout and No
    project options each list the right flag and update the URL, `?project=nope`
    shows "No project called nope", `max-upload-mb` went into Checkout from its edit
    form and out again with its default value kept, its page showed the Checkout link
    and then "No project", `?project=none` with every flag in a project showed "No
    flags outside a project", and `/projects`' "1 flag" opened the filtered list.
    Light and dark at 1280 px and 375 px; at 375 px the filter shares a row with
    Create flag and the page stays 375 px wide. As the seeded viewer: the filter and
    Project column without Create flag, and the flag page's Checkout link. The local
    `max-upload-mb` keeps a new `updated_at` from the round trip. Gates: `cargo test`
    315, `clippy`, `fmt --check`, `types:check`, `check`, `npm test` 555 and `build`
    all pass.

- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-242): record the as-built project filter`.
  - Result, 2026-12-09: all six updated. `architecture.md` gains a CQR-242 block under
    CQR-241's and the test count, 315. `admin-ui/README.md` describes the filter, the
    column, the empty states, the form field and the flag page's line. `roadmap.md`
    marks CQR-242 in review as PR #40, the number `gh` gives next.

- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/manage-projects`, stacked on #39.
  - Move CQR-242 to In Review and link the PR.
  - Commit: `docs(CQR-242): hand off the cycle`.
  - Result, 2026-12-09: pushed `feat/flags-in-projects` and opened
    [PR #40](https://github.com/qreidt/rs-feature-flags/pull/40) against
    `feat/manage-projects`, its body saying it is stacked on #39. CQR-242 is In Review
    with the PR linked.
