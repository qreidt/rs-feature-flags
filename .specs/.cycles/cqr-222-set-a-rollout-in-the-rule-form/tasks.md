# Tasks: Set a rollout in the rule form

CQR-222. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/set-a-rollout-in-the-rule-form`, cut from
`feat/bucket-users-into-rollouts-during-evaluation`. One commit per task, with its
checkbox update in the same commit.

- [x] **1. Save a rollout with the rule**
  - Move CQR-222 to In Progress in Linear when this task starts.
  - Write the tests of approach 5, except the seeder's, and see them fail.
  - Add the two fields, `rollout()`, and the saving in `store` and `update`, per
    approach 1.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-222): save a rollout with the rule`.
  - Result, 2026-12-06: CQR-222 moved to In Progress. 8 tests in
    `tests/targeting_rules.rs`. Six failed first; the edit form's props and "no
    percentage, no rollout" already held, and stay as guards. As-built delta: the
    `validate` attribute takes only literals in `regex(..)` and `.message(..)`, so the
    attribute's pattern and message repeat on `hash_attribute` rather than living in
    shared constants. `cargo test` passes 152. `clippy` and `fmt --check` are clean.

- [x] **2. Seed a 50% rollout rule**
  - Change the seeder test first and see it fail, then add the rule per approach 2.
  - Run `laravel db:seed` on a fresh local database for the browser check.
  - Done when: `cargo test` passes.
  - Commit: `feat(CQR-222): seed a 50% rollout rule`.
  - Result, 2026-12-06: `the_seeder_adds_a_rule_in_development` became
    `the_seeder_adds_two_rules_in_development` and failed first, finding 1 rule. The
    seeder adds position 2, no conditions, 50% by the default `id`, serving `true`.
    `the_seeded_rule_serves_brazil_and_not_the_us` still passes, as planned.
    `laravel migrate:fresh --seed` ran all 8 migrations and seeded the local database.
    `cargo test` passes 152. `clippy` and `fmt --check` are clean.

- [x] **3. Set the rollout in the form and show it on the flag page**
  - Write the `describeRollout` test and see it fail.
  - The type fields, `describeRollout`, the form section and the four sentences, per
    approaches 3 and 4.
  - Done when: `npm run types:check`, `npm run check`, `npm test` and `npm run build`
    pass.
  - Commit: `feat(CQR-222): set a rollout in the rule form`.
  - Result, 2026-12-06: the 3 `describeRollout` cases failed first: no such export.
    `TargetingRule` gains `rollout_percentage` and `hash_attribute`. The form gains
    the switch and both fields per approach 3. Off, they aren't rendered, so the form
    sends neither and the server reads both as missing: no `transform` change was
    needed, an as-built delta. On the flag page, `ConditionText` became `Parts`, which
    renders any sentence parts, and `RuleSentence` reads the four ways of approach 4.
    `npm run types:check`, `npm run check`, `npm test` (57 in the repo, 81 with the
    local worktree copy) and `npm run build` pass.

- [x] **4. Check it in the browser**
  - Approach 6, light and dark.
  - Commit: `docs(CQR-222): record the browser check`.
  - Result, 2026-12-06: on the seeded database in the built-in browser, signed in as
    `test@example.com`. The flag page read "2. 50% of users by `id` get `true`". On
    the add form the switch showed both fields; 101 by `1st` showed "Enter a whole
    number from 0 to 100." and the attribute's pattern message under their fields.
    Saving `plan is pro` at 25% by `id` read "3. If `plan` is `pro`, serve `true` to
    25% of users by `id`". Its edit form started on with 25 and `id`; turning it off
    and saving read "If `plan` is `pro`, serve `true`". Test attributes:
    `{"id": "u_8121"}` got Rule 2, `{"id": "u_5310"}` the default value, and
    `{"country": "BR", "id": "u_5310"}` Rule 1. Light and dark both read well, with no
    console errors. One fix, an as-built delta: the field's `max-w-40` also squeezed
    the percentage error onto two lines, so only a wrapper around the input is narrow,
    marked `data-slot="control"` so `Field` still spaces it. The four npm gates pass
    again after it.

- [x] **5. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-222): record the as-built rollout form`.
  - Result, 2026-12-06: `architecture.md` gains a CQR-222 block under Frontend
    structure, notes the second seeded rule and that the form sets the columns, and
    counts 152 Rust and 57 frontend tests. `product.md` and `roadmap.md` say the form
    sets a rollout and the flag page shows it, and the roadmap marks CQR-222
    implemented. `README.md` adds it to feature 4's progress and moves the build
    status to this branch. `features/admin-ui/README.md` gains the design decision and
    the ticket row. `.cycles/README.md` gains this cycle.

- [x] **6. Open the PR and update Linear**
  - Push the branch and open a PR against
    `feat/bucket-users-into-rollouts-during-evaluation`, stacked on #19.
  - Move CQR-222 to In Review and link the PR.
  - Commit: `docs(CQR-222): hand off the cycle`.
  - Result, 2026-12-06: PR #20,
    https://github.com/qreidt/rs-feature-flags/pull/20, against
    `feat/bucket-users-into-rollouts-during-evaluation`, stacked on #19. CQR-222 is In
    Review with the PR linked. `roadmap.md` and `.cycles/README.md` record the PR.
