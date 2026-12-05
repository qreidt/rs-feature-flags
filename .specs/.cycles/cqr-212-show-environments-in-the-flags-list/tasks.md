# Tasks: Show each flag's environments in the flags list

CQR-212. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/show-environments-in-the-flags-list`, stacked on
`feat/turn-a-flag-on-or-off-per-environment`. One commit per task, with its checkbox
update in the same commit.

- [x] **1. Load each flag's environment states in the list**
  - Move CQR-212 to In Progress in Linear when this task starts.
  - Change `flags::index` per approach 1, and add the test of approach 3.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-212): load each flag's environment states in the list`.
  - Result, 2026-12-05: CQR-212 moved to In Progress. `with` before `paginate` works,
    so the plan's risk didn't happen. `tests/flags.rs` gains 1 test, 29 in all.
    `cargo test` passes 86. `clippy` and `fmt --check` are clean.

- [x] **2. Show an environments column in the flags list**
  - Add the column to `Flags/Index.tsx`, per approach 2.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-212): show an environments column in the flags list`.
  - Result, 2026-12-05: the column as planned. One addition: the "on in this
    environment" check now had a second copy, so it moved into
    `resources/js/lib/flag-environments.ts` as `enabledEnvironmentIds`, used by the
    list and the flag page, with a 5-row unit test beside it (as-built note 1). All
    seven gates pass: `cargo test` 86, `npm test` 29, and `clippy`, `fmt --check`,
    `types:check`, `check` and `build` clean.

- [x] **3. Check it in a browser**
  - Walk through approach 4.
  - Record anything that differs from the plan as an as-built note in `plan.md`.
  - Commit: `docs(CQR-212): record the browser check`.
  - Result, 2026-12-05, in the built-in browser on `http://localhost:8000`, as
    `test@example.com`, after `laravel migrate:fresh --seed`: `/flags` shows the
    Environments column after Type, `checkout-redesign` with a green `development` and
    zinc `staging` and `production`, and the other three all zinc. At 1280 px the
    badges sit in one line. In the 800 px pane they wrap into a stack, which is the
    `flex-wrap` that lets the column take more environments (decision 1). Turning
    `max-upload-mb` on in `production` saved, and a fresh visit to `/flags` shows its
    green badge, with "on" and "off" in each badge's screen-reader text. The
    browser's Back button showed the list as it was before the toggle (as-built note
    2). Light and dark both read well. A reseed restored the data.

- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `features/admin-ui/README.md`, `product.md`, `roadmap.md`,
    `.specs/README.md` and `.cycles/README.md`. Feature 2 is complete with this cycle,
    pending the five PRs.
  - Commit: `docs(CQR-212): record the as-built environments column`.
  - Result, 2026-12-05: all six updated. The Back behavior joins the known gaps in
    `architecture.md`, and the `npm test` row notes that a local `.claude/worktrees/`
    copy inflates the count on this machine.

- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/turn-a-flag-on-or-off-per-environment`.
  - Move CQR-212 to In Review and link the PR.
  - Commit: `docs(CQR-212): hand off the cycle`.
  - Result, 2026-12-05: pushed and opened
    [PR #10](https://github.com/qreidt/rs-feature-flags/pull/10) against
    `feat/turn-a-flag-on-or-off-per-environment`. CQR-212 is In Review in Linear with
    the PR linked.
