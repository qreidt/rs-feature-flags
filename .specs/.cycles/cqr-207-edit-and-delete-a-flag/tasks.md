# Tasks: Edit and delete a flag

CQR-207. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/edit-and-delete-a-flag`, stacked on `feat/create-a-flag`. One commit per
task, with its checkbox update in the same commit.

- [x] **1. Update and delete flags**
  - Move CQR-207 to In Progress in Linear when this task starts.
  - Add `EditFlag`, `edit`, `update`, `destroy` and the routes, per approaches 1 and 2.
  - Add `Flags/Edit.tsx` with its heading only, for the tests' `component(..)` check.
  - Add the tests of approach 5.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-207): update and delete flags`.
  - Result, 2026-12-05: CQR-207 moved to In Progress. `ValidatesRequest` combines with
    a fill struct as sketched, `authorize` returning `request.authenticated()` directly
    after a `clippy` hint. `update!(flag { default_value, ..&input })` and
    `flag.delete()` worked as written. A request that sends `key` and `value_type`
    saves the rest and leaves both alone. `tests/flags.rs` gains 8 tests, 27 in all.
    `cargo test` passes 53. `clippy` and `fmt --check` are clean.

- [x] **2. Build the edit form and the delete dialog**
  - Add `defaultValueText` and its unit test, finish `Flags/Edit.tsx`, and add Edit,
    Delete and the dialog to `Flags/Show.tsx`, per approaches 3 and 4.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-207): build the edit form and the delete dialog`.
  - Result, 2026-12-05: as planned. Key and type sit in disabled `Field`s, so they show
    but aren't submitted. `default-value.test.ts` has 9 rows. The heading's Edit and
    Delete are outline buttons, and only the dialog's "Delete flag" is red. All seven
    gates pass: `cargo test` 53, `npm test` 24, and `clippy`, `fmt --check`,
    `types:check`, `check` and `build` clean.

- [x] **3. Check it in a browser**
  - Walk through approach 6.
  - Record anything that differs from the plan as an as-built note in `plan.md`.
  - Commit: `docs(CQR-207): record the browser check`.
  - Result, 2026-12-05, in the built-in browser on `http://localhost:8000`, as
    `test@example.com`: `max-upload-mb`'s edit form opens with its description and
    `25`, key and type disabled. An empty number shows "The default value must be a
    number." Saving `50` and a new description lands on the flag page with both, and
    Updated moves. `pricing-config`'s form starts from its JSON indented by 2. On
    `rate-limit`, Delete opens the dialog naming the key, Cancel closes it, and "Delete
    flag" removes the flag and lands on `/flags`, which lists the other five.

- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `features/admin-ui/README.md`, `roadmap.md`, `.specs/README.md`,
    `product.md` (feature 1 implemented, in review) and `.cycles/README.md`.
  - Commit: `docs(CQR-207): record the as-built edit and delete`.
  - Result, 2026-12-05: all six updated. `product.md` marks feature 1 implemented, and
    the roadmap's v1 row reads "started, feature 1 in review".

- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/create-a-flag`.
  - Move CQR-207 to In Review and link the PR.
  - Commit: `docs(CQR-207): hand off the cycle`.
  - Result, 2026-12-05: pushed and opened
    [PR #5](https://github.com/qreidt/rs-feature-flags/pull/5) against
    `feat/create-a-flag`. CQR-207 moved to In Review with the PR linked. The stack is
    #1 to #5, merged in that order.
