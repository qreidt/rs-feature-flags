# Tasks: Change a rollout's percentage from the flag page

CQR-223. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/change-a-rollouts-percentage-from-the-flag-page`, cut from
`feat/set-a-rollout-in-the-rule-form`. One commit per task, with its checkbox update in
the same commit.

- [x] **1. Change a rule's percentage alone**
  - Move CQR-223 to In Progress in Linear when this task starts.
  - Write the tests of approach 3 and see them fail.
  - Add `rules::rollout::update`, `NewRollout` and the route, per approach 1.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-223): change a rule's percentage alone`.
  - Result, 2026-12-06: CQR-223 moved to In Progress. 6 tests at the end of
    `tests/targeting_rules.rs`. Four failed first; the two 404 tests passed with no
    route at all, and stay as guards now that there is one. `rules::rollout::update`,
    `NewRollout` and the route are as planned, with the message in a
    `NOT_A_PERCENTAGE` constant for the parse guard, since the `validate` attribute
    takes only literals. `cargo test` passes 158. `clippy` and `fmt --check` are clean.

- [x] **2. Show the percentage control on the flag page**
  - `RolloutControl` on rollout rules, per approach 2.
  - Done when: `npm run types:check`, `npm run check`, `npm test` and `npm run build`
    pass.
  - Commit: `feat(CQR-223): change a rollout's percentage from the flag page`.
  - Result, 2026-12-06: `RolloutControl` per approach 2, under the sentence and
    description of each rule with a percentage. Its row is a `Field` whose
    `data-slot="control"` wrapper holds the input and Save, so the error sits under
    both with `Field`'s spacing. `npm run types:check`, `npm run check`, `npm test`
    (57 in the repo) and `npm run build` pass.

- [x] **3. Check it in the browser**
  - Approach 4, light and dark.
  - Commit: `docs(CQR-223): record the browser check`.
  - Result, 2026-12-06: on the local database from CQR-222's check, signed in again as
    `test@example.com` after the dev server restarted for the Rust change. Rule 3,
    `plan is pro`, got a 10% rollout from its edit form, so the page had two rollout
    rules. Rules 2 and 3 showed the control and rule 1 didn't. 101 on rule 2 showed
    "Enter a whole number from 0 to 100." under rule 2 only, kept the typed text and
    the scroll position. Saving 25 read "25% of users by `id` get `true`", with no
    error left. Test attributes: `{"id": "u_2077"}`, bucket 2822, got the default at
    25%, and Rule 2 after saving 50. Light and dark both read well. The console held
    only a connection reset from the server restart.

- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`. Feature 4 is complete with
    this cycle.
  - Commit: `docs(CQR-223): record the as-built percentage control`.
  - Result, 2026-12-06: `architecture.md` gains a CQR-223 block under Frontend
    structure and counts 158 tests. `product.md` describes the percentage field.
    `roadmap.md` says feature 4 is implemented and in review, and marks CQR-223
    implemented. `README.md` moves feature 4 to "Implemented, in review" and the build
    status to this branch. `features/admin-ui/README.md` gains the design decision and
    the ticket row. `.cycles/README.md` gains this cycle and says feature 4 is complete.

- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/set-a-rollout-in-the-rule-form`,
    stacked on #20.
  - Move CQR-223 to In Review and link the PR.
  - Commit: `docs(CQR-223): hand off the cycle`.
  - Result, 2026-12-06: PR #21,
    https://github.com/qreidt/rs-feature-flags/pull/21, against
    `feat/set-a-rollout-in-the-rule-form`, stacked on #20. CQR-223 is In Review with the
    PR linked. `roadmap.md`, `README.md` and `.cycles/README.md` record the PR.
