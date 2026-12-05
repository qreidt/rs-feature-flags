# Tasks: The flags list

CQR-204. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/list-flags`, stacked on `feat/add-the-flags-table-and-flag-model`. One
commit per task, with its checkbox update in the same commit.

- [x] **1. Seed example flags**
  - Move CQR-204 to In Progress in Linear when this task starts.
  - Add the `flags` seeder and call it from `database`, per approach 1.
  - Done when: `cargo clippy --all-targets` and `cargo fmt --check` pass, and
    `laravel db:seed flags` adds the four flags locally.
  - Commit: `feat(CQR-204): seed example flags`.
  - Result, 2026-12-05: CQR-204 moved to In Progress. The `flags` seeder creates the
    four flags with one `create!([..])` over factories. `laravel migrate` ran the
    CQR-203 migration locally, then `laravel db:seed flags` added the four flags in
    6 ms. `clippy` and `fmt --check` are clean.

- [x] **2. List flags at /flags**
  - Add `flags::index` and the route, per approach 2.
  - Add the page and the shared pieces, per approach 3, and move the dashboard onto
    `EmptyState`.
  - Add the tests of approach 4.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-204): list flags at /flags`.
  - Result, 2026-12-05: the handler compiled once `props` came from
    `laravel::inertia`, not the prelude. The paginator serializes as planned, and
    `?page=2` works with no extra code. `tests/flags.rs` gains 4 tests, 7 in all.
    All seven gates pass: `cargo test` 33, `npm test` 15, and `clippy`, `fmt --check`,
    `types:check`, `check` and `build` clean.

- [x] **3. Check it in a browser**
  - Walk through approach 5.
  - Record anything that differs from the plan as an as-built note in `plan.md`.
  - Commit: `docs(CQR-204): record the browser check`.
  - Result, 2026-12-05, in the built-in browser on `http://localhost:8000`, signed in as
    `test@example.com`: the sidebar's Flags item opens the list with the four seeded
    flags sorted by key, each with its badge and value, and the JSON value truncated.
    The current-item bar slides between Flags and Dashboard with no console errors
    (as-built note 2). Light and dark read cleanly at desktop width. At 375 px the
    table scrolls inside its container and the page is 375 px wide (note 5). The
    dashboard placeholder and the paginator are as-built notes 3 and 4.

- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `features/admin-ui/README.md`, `roadmap.md`, `.specs/README.md`
    and `.cycles/README.md`.
  - Commit: `docs(CQR-204): record the as-built flags list`.
  - Result, 2026-12-05: all five updated. `architecture.md` drops the `motion` gap and
    the Flags 404, and adds the dashboard placeholder gap. The roadmap closes the
    `motion` risk.

- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/add-the-flags-table-and-flag-model`.
  - Move CQR-204 to In Review and link the PR.
  - Commit: `docs(CQR-204): hand off the cycle`.
  - Result, 2026-12-05: pushed and opened
    [PR #2](https://github.com/qreidt/rs-feature-flags/pull/2) against
    `feat/add-the-flags-table-and-flag-model`. CQR-204 moved to In Review with the PR
    linked. CQR-205's branch is cut from this one.

- [x] **6. List flags newest update first**
  - Requested after review, 2026-12-05: list flags from the latest `updated_at` to the
    oldest, in place of decision 1's key order.
  - Order `flags::index` by `updated_at` then `id`, both descending, and replace the
    key-order test.
  - Done when: all seven gates pass.
  - Commit: `fix(CQR-204): list flags newest update first`.
  - Result, 2026-12-05: as planned. All seven gates pass: `cargo test` 34, `npm test`
    15, and `clippy`, `fmt --check`, `types:check`, `check` and `build` clean. Merged
    forward into CQR-205, CQR-206 and CQR-207's branches.
