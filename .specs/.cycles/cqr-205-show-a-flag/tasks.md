# Tasks: The flag page

CQR-205. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/show-a-flag`, stacked on `feat/list-flags`. One commit per task, with its
checkbox update in the same commit.

- [x] **1. Show a flag at /flags/{key}**
  - Move CQR-205 to In Progress in Linear when this task starts.
  - Bind `Flag` by key and add `flags::show` and its route, per approach 1.
  - Add `Flags/Show.tsx`, per approach 2, and link the list rows, per approach 3.
  - Add the tests of approach 4.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-205): show a flag at /flags/{key}`.
  - Result, 2026-12-05: CQR-205 moved to In Progress. `#[model(route_key = "key")]`
    and `show(flag: Flag)` worked as sketched: an unknown key and a numeric id both
    404 before the handler runs. `tests/flags.rs` gains 4 tests, 11 in all. All seven
    gates pass: `cargo test` 37, `npm test` 15, and `clippy`, `fmt --check`,
    `types:check`, `check` and `build` clean, after `vp check --fix` reflowed two lines
    of `Show.tsx`.

- [x] **2. Check it in a browser**
  - Walk through approach 5.
  - Record anything that differs from the plan as an as-built note in `plan.md`.
  - Commit: `docs(CQR-205): record the browser check`.
  - Result, 2026-12-05, in the built-in browser on `http://localhost:8000`, as
    `test@example.com`: the four list rows link to `/flags/<key>`. `pricing-config`
    shows its description, type and default value as indented JSON, tab titled with
    the key. `welcome-message` shows `"Welcome back!"` with its quotes. The back link
    returns to `/flags`, and Flags stays the current sidebar item on the flag page.
    Dark and light both read cleanly. As-built note 2 covers the sign-in again.

- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `features/admin-ui/README.md`, `roadmap.md`, `.specs/README.md`
    and `.cycles/README.md`.
  - Commit: `docs(CQR-205): record the as-built flag page`.
  - Result, 2026-12-05: all five updated.

- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/list-flags`.
  - Move CQR-205 to In Review and link the PR.
  - Commit: `docs(CQR-205): hand off the cycle`.
  - Result, 2026-12-05: pushed and opened
    [PR #3](https://github.com/qreidt/rs-feature-flags/pull/3) against
    `feat/list-flags`. CQR-205 moved to In Review with the PR linked. CQR-206's branch
    is cut from this one.
