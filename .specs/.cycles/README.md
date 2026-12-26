# `.cycles`: one folder per cycle of work

A cycle is one Linear issue worth of work, in the Linear project
[rs-feature-flags](https://linear.app/cqr/project/rs-feature-flags-d369576b8d31).
Each cycle folder holds the full spec for that work:

1. `request.md`: the brief as received. Nobody edits it after intake, except to fold in
   the decisions of a refinement round.
2. `plan.md`, `scenarios.feature` and `tasks.md`: written by the `refine-request` command
   after one round of questions. `tasks.md` uses the `[ ]`, `[-]` and `[x]` markers.

Name the folder `cqr-<n>-<slug>`, after the Linear issue. If the cycle starts before the
issue exists, name the folder `<slug>` alone and rename it when the issue exists. Work
happens on a `feat/<slug>` branch, and a `cycle` commit on that branch carries the folder.

When the build deviates from the spec, record the deviation as an as-built delta in the
cycle's spec files. Do not rewrite the original brief.

The other files under `.specs/` are the canonical current-state docs, indexed in
[`../README.md`](../README.md). Update them in the same change that ships the code.

## Cycles

- [CQR-196](https://linear.app/cqr/issue/CQR-196/add-catalyst-ui-kit-dependencies), folder
  [cqr-196-catalyst-ui-kit-dependencies/](./cqr-196-catalyst-ui-kit-dependencies/).
  Add the Catalyst UI kit dependencies, step 1 of the Catalyst integration plan, with
  [CQR-197](https://linear.app/cqr/issue/CQR-197) folded in: copy the 27 components into
  `resources/js/components/catalyst/`.
  **Status: implemented** on 2026-12-04, branch `feat/add-catalyst-ui-kit-dependencies`,
  which became the default branch `main` the same day, replacing `master`. CQR-196 and
  CQR-197 are Done. One refinement round,
  six decisions, folded into
  [request.md](./cqr-196-catalyst-ui-kit-dependencies/request.md). This cycle also
  seeded the canonical `.specs/` docs. All 8 tasks complete in
  [tasks.md](./cqr-196-catalyst-ui-kit-dependencies/tasks.md).
  Installed `@headlessui/react` 2.2.10, `motion` 15.0.1, `clsx` 2.1.1 and
  `@heroicons/react` 2.2.0, with one React 19.3.0 and no peer warnings. `motion` 15 was
  released the same day, three majors past the kit's tested 12.x. Its imports
  type-check, and CQR-200 owns the runtime check. The 27 components are committed as
  shipped, then formatted with no token changes, then given two type-only lint fixes:
  `DateType` in `input.tsx` had collapsed to `string`, and `PaginationPage` interpolated
  `ReactNode` into its aria-label. `types:check`, `check` and `build` pass. Found along
  the way, both older than this cycle: the local Node 22.14.0 is below the required
  `^22.18.0`, and `npm audit`'s 2 high findings come from `vgpu`, which CQR-202
  removes.
- [CQR-198](https://linear.app/cqr/issue/CQR-198/route-catalyst-links-through-inertia),
  folder [cqr-198-route-catalyst-links-through-inertia/](./cqr-198-route-catalyst-links-through-inertia/).
  Route Catalyst links through Inertia, step 3 of the Catalyst integration plan, with
  [CQR-199](https://linear.app/cqr/issue/CQR-199) folded in: switch the app font to Inter.
  **Status: implemented** on 2026-12-04, branch `feat/route-catalyst-links-through-inertia`,
  fast-forwarded into `main` the same day. CQR-198 and CQR-199 are Done. One round of
  four questions plus a follow-up, six decisions, folded into
  [request.md](./cqr-198-route-catalyst-links-through-inertia/request.md). `link.tsx`
  renders Inertia's `Link` with `InertiaLinkProps`, type-checking against every kit
  component with no narrowing. Catalyst links are for app URLs only, and a
  development-only hook warns about any other `href` through `isAppHref` in
  `resources/js/lib/app-href.ts`. A new `npm test` script runs its 15-row table on the
  Vitest bundled with Vite+. Inter comes from rsms.me as `InterVariable`, since
  fonts.bunny.net's build ignored `cv11`. The progress bar is zinc 500. All five
  gates pass, `cargo test` included. All 8 tasks complete in
  [tasks.md](./cqr-198-route-catalyst-links-through-inertia/tasks.md). The click check
  and the production bundle check move to CQR-200.
- [CQR-201](https://linear.app/cqr/issue/CQR-201/add-sign-in-and-sign-out), folder
  [cqr-201-add-sign-in-and-sign-out/](./cqr-201-add-sign-in-and-sign-out/).
  Add sign in and sign out, step 6 of the Catalyst integration plan.
  **Status: implemented** on 2026-12-04, branch `feat/add-sign-in-and-sign-out`,
  fast-forwarded into `main` the same day. CQR-201 is Done. One round of four questions, nine
  decisions, folded into [request.md](./cqr-201-add-sign-in-and-sign-out/request.md).
  Users come from the seeder only, Remember me stays, a lockout after 5 failed attempts
  is a form error, and every page gets `auth.user`. No history encryption and no
  temporary Sign out button. Built as planned in
  [plan.md](./cqr-201-add-sign-in-and-sign-out/plan.md): the `session` handler with
  `create`, `store` and `destroy`, the Catalyst sign-in page, and 18 feature tests in
  `tests/auth.rs` covering [scenarios.feature](./cqr-201-add-sign-in-and-sign-out/scenarios.feature).
  The throttle turned out to be a rate, one attempt every 12 seconds after the first 5,
  rather than a one-minute lockout. Checked in the built-in browser: wrong password,
  lockout, light and dark, phone width, and a real sign-in as `test@example.com`. A
  later run in a narrower dark pane found the form unreadable below 1024 px, fixed by
  putting the kit demo's page colors on `<html>` in `app.html`. All seven gates pass.
  All 10 tasks complete in [tasks.md](./cqr-201-add-sign-in-and-sign-out/tasks.md).
- [CQR-200](https://linear.app/cqr/issue/CQR-200/build-the-app-shell-layout-with-the-catalyst-sidebar),
  folder [cqr-200-build-the-app-shell-layout/](./cqr-200-build-the-app-shell-layout/).
  Build the app shell layout with the Catalyst sidebar, step 5 of the Catalyst
  integration plan, with [CQR-202](https://linear.app/cqr/issue/CQR-202) folded in: the
  dashboard behind auth, and the Welcome page removed.
  **Status: implemented** on 2026-12-05, branch `feat/build-the-app-shell-layout`,
  fast-forwarded into `main` the same day. CQR-200 and CQR-202 are Done. One round of three questions, eleven decisions, folded into
  [request.md](./cqr-200-build-the-app-shell-layout/request.md). Built as planned in
  [plan.md](./cqr-200-build-the-app-shell-layout/plan.md): `layouts/app-layout.tsx`
  with the app name, five nav items, and a Sign out menu in the sidebar footer and the
  mobile top bar. The dashboard at `/dashboard` is the home page, `/` redirects there or
  to `/login`, and signing in falls back to it. Nav items for features not built yet are
  links that 404. History encryption is on, and signing out clears it. Welcome, its
  images and `vgpu` are gone, and `npm audit` is clean. 7 tests in `tests/dashboard.rs`
  cover [scenarios.feature](./cqr-200-build-the-app-shell-layout/scenarios.feature).
  Checked in the built-in browser at 375, 838 and 1280 px, light and dark. `motion` 15
  draws the current-item bar, but its move between items waits for a second page. All
  seven gates pass. All 9 tasks complete in
  [tasks.md](./cqr-200-build-the-app-shell-layout/tasks.md).
- [CQR-203](https://linear.app/cqr/issue/CQR-203/add-the-flags-table-and-flag-model),
  folder [cqr-203-add-the-flags-table-and-flag-model/](./cqr-203-add-the-flags-table-and-flag-model/).
  Add the flags table and Flag model, step 1 of 5 for feature 1, Feature flags.
  **Status: implemented** on 2026-12-05, branch `feat/add-the-flags-table-and-flag-model`,
  merged into `main` as PR #1. No question round: the ticket's decisions were
  confirmed when the feature 1 tickets were drafted. Built as planned in
  [plan.md](./cqr-203-add-the-flags-table-and-flag-model/plan.md): the `flags` table
  with a unique 64-character `key`, a `value_type` enum column and a `jsonb`
  `default_value`, the `Flag` model, `FlagFactory` with a state per type, and
  `ValueType::parse`, which turns a form's text into a typed value. 3 tests in
  `tests/flags.rs`. The Rust gates pass, 29 tests. Tasks in
  [tasks.md](./cqr-203-add-the-flags-table-and-flag-model/tasks.md).
- [CQR-204](https://linear.app/cqr/issue/CQR-204/list-flags-at-flags), folder
  [cqr-204-list-flags/](./cqr-204-list-flags/). List flags at `/flags`, step 2 of 5 for
  feature 1. **Status: implemented** on 2026-12-05, branch `feat/list-flags`, stacked on
  CQR-203's branch, merged as PR #2. Built as planned in
  [plan.md](./cqr-204-list-flags/plan.md): `flags::index` with `paginate(50)`, newest update first,
  the `Flags/Index` page with a type badge per row, a shared `EmptyState` and a
  `Paginator` over the kit's `Pagination`, and a `flags` seeder with four example
  flags. 5 more tests in `tests/flags.rs`, 34 in all. The browser check saw `motion` 15
  slide the sidebar's bar between Dashboard and Flags, closing that roadmap risk. All
  seven gates pass. Tasks in [tasks.md](./cqr-204-list-flags/tasks.md).
- [CQR-205](https://linear.app/cqr/issue/CQR-205/show-a-flag-at-flagskey), folder
  [cqr-205-show-a-flag/](./cqr-205-show-a-flag/). Show a flag at `/flags/{key}`, step 3
  of 5 for feature 1. **Status: implemented** on 2026-12-05, branch `feat/show-a-flag`,
  stacked on `feat/list-flags`, merged as PR #3. Built as planned in
  [plan.md](./cqr-205-show-a-flag/plan.md): `Flag` binds by key through
  `#[model(route_key = "key")]`, `flags::show` renders `Flags/Show` with a description
  list and indented JSON for json values, and the list rows link to it. 4 more tests in
  `tests/flags.rs`, 38 in all. Checked in the built-in browser, light and dark. All
  seven gates pass. Tasks in [tasks.md](./cqr-205-show-a-flag/tasks.md).
- [CQR-206](https://linear.app/cqr/issue/CQR-206/create-a-flag), folder
  [cqr-206-create-a-flag/](./cqr-206-create-a-flag/). Create a flag, step 4 of 5 for
  feature 1. **Status: implemented** on 2026-12-05, branch `feat/create-a-flag`,
  stacked on `feat/show-a-flag`, merged as PR #4. Built per
  [plan.md](./cqr-206-create-a-flag/plan.md): `flags::create` and `flags::store`, the
  `NewFlag` fill struct with the key rules and the reserved `create`, and
  `Flags/Create` with a `DefaultValueInput` that follows the type. One delta: the
  browser check showed errors in two rounds, so the default value check moved from the
  handler into a `FitsValueType` rule (as-built note 1). 8 more tests in
  `tests/flags.rs`, 46 in all. All seven gates pass. Tasks in
  [tasks.md](./cqr-206-create-a-flag/tasks.md).
- [CQR-207](https://linear.app/cqr/issue/CQR-207/edit-and-delete-a-flag), folder
  [cqr-207-edit-and-delete-a-flag/](./cqr-207-edit-and-delete-a-flag/). Edit and delete
  a flag, step 5 of 5 for feature 1. **Status: implemented** on 2026-12-05, branch
  `feat/edit-and-delete-a-flag`, stacked on `feat/create-a-flag`, merged as PR
  #5. Built as planned in [plan.md](./cqr-207-edit-and-delete-a-flag/plan.md):
  `flags::edit`, `update` and `destroy`, the `EditFlag` fill struct with no key or type
  field and a `rules` hook that checks the default value against the stored type,
  `Flags/Edit` with key and type disabled, and a confirmation `Dialog` on the flag
  page. 8 more tests in `tests/flags.rs`, 54 in all, and a 9-row `defaultValueText`
  unit test, 24 in all. All seven gates pass. Feature 1 is complete with this cycle,
  merged into `main` on 2026-12-05. Tasks in [tasks.md](./cqr-207-edit-and-delete-a-flag/tasks.md).
- [CQR-208](https://linear.app/cqr/issue/CQR-208/add-the-environments-table-and-environment-model),
  folder
  [cqr-208-add-the-environments-table-and-environment-model/](./cqr-208-add-the-environments-table-and-environment-model/).
  Add the environments table and Environment model, step 1 of 5 for feature 2.
  **Status: implemented** on 2026-12-05, branch
  `feat/add-the-environments-table-and-environment-model`, cut from `main`, merged
  as PR #6. No question round: the ticket's decisions were settled when
  the feature 2 tickets were written. Built as planned in
  [plan.md](./cqr-208-add-the-environments-table-and-environment-model/plan.md): the
  `environments` table, the `Environment` model bound by key, `EnvironmentFactory`, and
  an `environments` seeder that adds `development`, `staging` and `production` in that
  order, called by `database` before `flags`. 3 tests in `tests/environments.rs`, 57 in
  all. All seven gates pass. Tasks in
  [tasks.md](./cqr-208-add-the-environments-table-and-environment-model/tasks.md).
- [CQR-209](https://linear.app/cqr/issue/CQR-209/list-and-create-environments-at-environments),
  folder [cqr-209-list-and-create-environments/](./cqr-209-list-and-create-environments/).
  List and create environments at `/environments`, step 2 of 5 for feature 2.
  **Status: implemented** on 2026-12-05, branch `feat/list-and-create-environments`,
  stacked on `feat/add-the-environments-table-and-environment-model`, merged as PR #7
  into `main`. Built as planned in
  [plan.md](./cqr-209-list-and-create-environments/plan.md): `environments::index`,
  `create` and `store`, the `NewEnvironment` fill struct with `NewFlag`'s key rules,
  and the `Environments/Index` and `Environments/Create` pages. The sidebar's
  Environments item works now. 7 more tests in `tests/environments.rs`, 64 in all.
  Checked in the built-in browser, light and dark. All seven gates pass. Tasks in
  [tasks.md](./cqr-209-list-and-create-environments/tasks.md).
- [CQR-210](https://linear.app/cqr/issue/CQR-210/edit-and-delete-an-environment), folder
  [cqr-210-edit-and-delete-an-environment/](./cqr-210-edit-and-delete-an-environment/).
  Edit and delete an environment, step 3 of 5 for feature 2. **Status: implemented** on
  2026-12-05, branch `feat/edit-and-delete-an-environment`, stacked on
  `feat/list-and-create-environments`, merged as PR #8. Built as planned in
  [plan.md](./cqr-210-edit-and-delete-an-environment/plan.md): `environments::edit`,
  `update` and `destroy`, the `EditEnvironment` fill struct with only `description`,
  and `Environments/Edit` with the key disabled and a delete `Dialog`. List rows link
  to it. 8 more tests in `tests/environments.rs`, 72 in all. Checked in the built-in
  browser, the empty list included. All seven gates pass. Tasks in
  [tasks.md](./cqr-210-edit-and-delete-an-environment/tasks.md).
- [CQR-211](https://linear.app/cqr/issue/CQR-211/turn-a-flag-on-or-off-per-environment),
  folder
  [cqr-211-turn-a-flag-on-or-off-per-environment/](./cqr-211-turn-a-flag-on-or-off-per-environment/).
  Turn a flag on or off per environment, step 4 of 5 for feature 2. **Status:
  implemented** on 2026-12-05, branch `feat/turn-a-flag-on-or-off-per-environment`,
  stacked on `feat/edit-and-delete-an-environment`, merged as PR #9. Built
  per [plan.md](./cqr-211-turn-a-flag-on-or-off-per-environment/plan.md): the
  `flag_environments` table with cascading foreign keys and a unique pair, the
  `FlagEnvironment` model, the app's first relationships, an upserting
  `flags::environments::update`, and a switch per environment on `Flags/Show`. One
  planned difference from the ticket: the handler is nested in the flags module, as
  `routing.md` nests sub-resources, not a top-level `flag_environments.rs`. One test
  delta: the guest test sends Inertia's headers to get the redirect (as-built note 1).
  13 tests in `tests/flag_environments.rs`, 85 in all. Checked in the built-in
  browser. All seven gates pass. Tasks in
  [tasks.md](./cqr-211-turn-a-flag-on-or-off-per-environment/tasks.md).
- [CQR-212](https://linear.app/cqr/issue/CQR-212/show-each-flags-environments-in-the-flags-list),
  folder
  [cqr-212-show-environments-in-the-flags-list/](./cqr-212-show-environments-in-the-flags-list/).
  Show each flag's environments in the flags list, step 5 of 5 for feature 2.
  **Status: implemented** on 2026-12-05, branch
  `feat/show-environments-in-the-flags-list`, stacked on
  `feat/turn-a-flag-on-or-off-per-environment`, merged as PR #10. Built per
  [plan.md](./cqr-212-show-environments-in-the-flags-list/plan.md): `flags::index`
  eager-loads each flag's rows and passes the environments, and `Flags/Index` adds a
  column of green or zinc badges. Two as-built notes: the shared
  `enabledEnvironmentIds` helper with a 5-row unit test, and Back showing the list
  from history. 1 more test in `tests/flags.rs`, 86 in all, and `npm test` 29. All
  seven gates pass. Feature 2 is complete with this cycle, merged into `main` on 2026-12-05.
  Tasks in [tasks.md](./cqr-212-show-environments-in-the-flags-list/tasks.md).
- [CQR-213](https://linear.app/cqr/issue/CQR-213/add-the-targeting-rules-table-and-targetingrule-model),
  folder
  [cqr-213-add-the-targeting-rules-table-and-targeting-rule-model/](./cqr-213-add-the-targeting-rules-table-and-targeting-rule-model/).
  Add the targeting_rules table and TargetingRule model, step 1 of 7 for feature 3.
  **Status: implemented** on 2026-12-05, branch
  `feat/add-the-targeting-rules-table-and-targeting-rule-model`, cut from `main`, merged as PR #11. No
  question round: the decisions were settled with the feature 3 tickets and the
  [Targeting Rules spec](https://claude.ai/artifact/TN2CLni1EsfjpWFw6fdqoo). Built as
  planned in
  [plan.md](./cqr-213-add-the-targeting-rules-table-and-targeting-rule-model/plan.md):
  the `targeting_rules` table with a cascading foreign key to `flag_environments` and a
  plain `(flag_environment_id, position)` index, the `TargetingRule` model with
  `Json<Vec<Condition>>` conditions and a nine-value `Operator`, `TargetingRuleFactory`,
  and `FlagEnvironment::targeting_rules`. One addition: `Condition::new`. 7 tests in
  `tests/targeting_rules.rs`, 93 in all. The Rust gates pass, and the frontend is
  unchanged. Tasks in
  [tasks.md](./cqr-213-add-the-targeting-rules-table-and-targeting-rule-model/tasks.md).
- [CQR-214](https://linear.app/cqr/issue/CQR-214/evaluate-a-flag-for-a-users-attributes),
  folder
  [cqr-214-evaluate-a-flag-for-a-users-attributes/](./cqr-214-evaluate-a-flag-for-a-users-attributes/).
  Evaluate a flag for a user's attributes, step 2 of 7 for feature 3. **Status:
  implemented** on 2026-12-05, branch `feat/evaluate-a-flag-for-a-users-attributes`,
  stacked on `feat/add-the-targeting-rules-table-and-targeting-rule-model`, merged as PR #12. Built as planned in [plan.md](./cqr-214-evaluate-a-flag-for-a-users-attributes/plan.md):
  `src/evaluation.rs` with `evaluate`, `FlagDefinition`, `RuleDefinition`,
  `Evaluation` and a flat-serializing `Reason`, and a 50-case
  `tests/fixtures/evaluation-cases.json` that feature 5's SDK will share. Numbers print
  as JavaScript prints them, so `10.0` compares as `10`. 1 test in `tests/evaluation.rs`
  runs every case with no database, 94 in all. The Rust gates and `npm run check`
  pass. Tasks in
  [tasks.md](./cqr-214-evaluate-a-flag-for-a-users-attributes/tasks.md).
- [CQR-215](https://linear.app/cqr/issue/CQR-215/show-each-environments-rules-on-the-flag-page),
  folder
  [cqr-215-show-each-environments-rules-on-the-flag-page/](./cqr-215-show-each-environments-rules-on-the-flag-page/).
  Show each environment's rules on the flag page, step 3 of 7 for feature 3.
  **Status: implemented** on 2026-12-05, branch
  `feat/show-each-environments-rules-on-the-flag-page`, stacked on
  `feat/evaluate-a-flag-for-a-users-attributes`, merged as PR #13. Built
  as planned in [plan.md](./cqr-215-show-each-environments-rules-on-the-flag-page/plan.md): one
  nested, constrained eager load in `flags::show`, `describeCondition` returning
  sentence parts, a block per environment on `Flags/Show` with numbered rules, an
  "Everyone else gets" line, and dimmed rules when off, and a seeded `country` rule on
  `checkout-redesign` in `development`. 4 more tests in `tests/targeting_rules.rs`, 98
  in all, and a 9-row `describeCondition` test, 38 in all. Checked in the built-in
  browser, light and dark. All seven gates pass. Tasks in
  [tasks.md](./cqr-215-show-each-environments-rules-on-the-flag-page/tasks.md).
- [CQR-216](https://linear.app/cqr/issue/CQR-216/add-a-targeting-rule), folder
  [cqr-216-add-a-targeting-rule/](./cqr-216-add-a-targeting-rule/). Add a targeting
  rule, step 4 of 7 for feature 3. **Status: implemented** on 2026-12-05, branch
  `feat/add-a-targeting-rule`, stacked on
  `feat/show-each-environments-rules-on-the-flag-page`, merged as PR #14. Built per
  [plan.md](./cqr-216-add-a-targeting-rule/plan.md), with five as-built notes:
  `rules::{create, store}` two levels deep, `NewTargetingRule` with a list of
  `NewCondition`s, `FitsOperator` checking values against the sibling operator, a new
  row created off, the rule added last, and a shared `TargetingRuleForm` whose rows
  live in state and reach the request through `transform`. `attribute` became an
  `Option` so a blank one doesn't hide the served value's error. 13 more tests in
  `tests/targeting_rules.rs`, 111 in all, and 11 more frontend test rows, 49 in all.
  Checked in the built-in browser on boolean, number, JSON and string flags, light and
  dark. All seven gates pass. Tasks in
  [tasks.md](./cqr-216-add-a-targeting-rule/tasks.md).
- [CQR-217](https://linear.app/cqr/issue/CQR-217/edit-and-delete-a-targeting-rule),
  folder
  [cqr-217-edit-and-delete-a-targeting-rule/](./cqr-217-edit-and-delete-a-targeting-rule/).
  Edit and delete a targeting rule, step 5 of 7 for feature 3. **Status: implemented**
  on 2026-12-05, branch `feat/edit-and-delete-a-targeting-rule`, stacked on
  `feat/add-a-targeting-rule`, merged as PR #15. Built as planned in
  [plan.md](./cqr-217-edit-and-delete-a-targeting-rule/plan.md): `rules::{edit,
  update, destroy}` on `{targeting_rule}`, `ensure_rule_of` returning 404 for a rule
  of another flag or environment, `update` reusing `NewTargetingRule` and keeping the
  position, and `Flags/Rules/Edit` with `TargetingRuleForm` filled in and a delete
  dialog, reached from an "Edit" link per rule. 7 more tests in
  `tests/targeting_rules.rs`, 118 in all. Checked in the built-in browser, light and
  dark. All seven gates pass. Tasks in
  [tasks.md](./cqr-217-edit-and-delete-a-targeting-rule/tasks.md).
- [CQR-218](https://linear.app/cqr/issue/CQR-218/reorder-targeting-rules), folder
  [cqr-218-reorder-targeting-rules/](./cqr-218-reorder-targeting-rules/). Reorder
  targeting rules, step 6 of 7 for feature 3. **Status: implemented** on 2026-12-05,
  branch `feat/reorder-targeting-rules`, stacked on
  `feat/edit-and-delete-a-targeting-rule`, merged as PR #16. Built as
  planned in
  [plan.md](./cqr-218-reorder-targeting-rules/plan.md): `rules::position::update` on
  `PUT .../rules/{targeting_rule}/position`, a `MoveRule` with a `Direction`, and a
  swap with the neighbor in one transaction over the row's rules, locked with
  `lock_for_update`. Up and down arrows per rule on `Flags/Show`, the ends hidden with
  `invisible`. 8 more tests in `tests/targeting_rules.rs`, 126 in all. Checked in the
  built-in browser, light and dark. All seven gates pass. Tasks in
  [tasks.md](./cqr-218-reorder-targeting-rules/tasks.md).
- [CQR-219](https://linear.app/cqr/issue/CQR-219/test-attributes-on-the-flag-page),
  folder
  [cqr-219-test-attributes-on-the-flag-page/](./cqr-219-test-attributes-on-the-flag-page/).
  Test attributes on the flag page, step 7 of 7 for feature 3. **Status:
  implemented** on 2026-12-05, branch `feat/test-attributes-on-the-flag-page`, stacked
  on `feat/reorder-targeting-rules`, merged as PR #17. Built per
  [plan.md](./cqr-219-test-attributes-on-the-flag-page/plan.md), with one as-built
  note: `flags::evaluations::store` on `POST /flags/{flag}/evaluations`, an
  `EvaluateFlag` checked by `JsonObject`, `evaluate` per environment, and the results
  as the app's first Inertia flash data, shown in a table under a "Test attributes"
  form on `Flags/Show`. `dont_flash(["attributes"])` keeps rejected attributes out of
  the session. 8 tests in `tests/evaluations.rs`, 134 in all, and a 5-row
  `describeReason` test, 54 in all. Checked in the built-in browser, light and dark.
  All seven gates pass. Feature 3 is complete with this cycle, merged into `main` on 2026-12-05. Tasks in
  [tasks.md](./cqr-219-test-attributes-on-the-flag-page/tasks.md).
- [CQR-220](https://linear.app/cqr/issue/CQR-220/add-rollout-columns-to-targeting-rules),
  folder
  [cqr-220-add-rollout-columns-to-targeting-rules/](./cqr-220-add-rollout-columns-to-targeting-rules/).
  Add rollout columns to targeting_rules, step 1 of 4 for feature 4. **Status:
  implemented** on 2026-12-06, branch `feat/add-rollout-columns-to-targeting-rules`,
  cut from `main`, merged as PR #18. No question round: the decisions were settled with the feature 4
  tickets and the
  [Percentage Rollouts spec](https://claude.ai/artifact/9QpEGGhSsfEoDGLnrJS9GP). Built
  as planned in
  [plan.md](./cqr-220-add-rollout-columns-to-targeting-rules/plan.md): a forward
  migration adds a nullable `rollout_percentage` integer and a `hash_attribute` string
  defaulting to `id` to `targeting_rules`, `TargetingRule` reads them as
  `Option<i32>` and a `#[default]` `String`, and `TargetingRuleFactory` gains a
  `rollout(percentage)` state. 5 more tests in `tests/targeting_rules.rs`, 139 in all.
  The Rust gates pass, and the frontend is unchanged. Tasks in
  [tasks.md](./cqr-220-add-rollout-columns-to-targeting-rules/tasks.md).
- [CQR-221](https://linear.app/cqr/issue/CQR-221/bucket-users-into-rollouts-during-evaluation),
  folder
  [cqr-221-bucket-users-into-rollouts-during-evaluation/](./cqr-221-bucket-users-into-rollouts-during-evaluation/).
  Bucket users into rollouts during evaluation, step 2 of 4 for feature 4. **Status:
  implemented** on 2026-12-06, branch
  `feat/bucket-users-into-rollouts-during-evaluation`, stacked on
  `feat/add-rollout-columns-to-targeting-rules`, merged as PR #19. No question
  round. Built per [plan.md](./cqr-221-bucket-users-into-rollouts-during-evaluation/plan.md), with two
  as-built notes: the check is named `includes`, and the hash attribute HTTP test also
  sends a user inside by `id` but outside by `company_id`, since the planned one
  passed before the change. A public `evaluation::bucket`, double FNV-1a modulo
  10,000, matches all 13 cases of the new `bucket-cases.json` computed in JavaScript.
  `FlagDefinition` gains `key` and `RuleDefinition` an optional `rollout`, checked
  after the conditions: a user outside falls through. 15 rollout cases bring
  `evaluation-cases.json` to 65. 5 more tests, 144 in all. The Rust gates pass, and
  the frontend is unchanged. Tasks in
  [tasks.md](./cqr-221-bucket-users-into-rollouts-during-evaluation/tasks.md).
- [CQR-222](https://linear.app/cqr/issue/CQR-222/set-a-rollout-in-the-rule-form),
  folder
  [cqr-222-set-a-rollout-in-the-rule-form/](./cqr-222-set-a-rollout-in-the-rule-form/).
  Set a rollout in the rule form, step 3 of 4 for feature 4. **Status: implemented**
  on 2026-12-06, branch `feat/set-a-rollout-in-the-rule-form`, stacked on
  `feat/bucket-users-into-rollouts-during-evaluation`, merged as PR #20. No question
  round. Built per [plan.md](./cqr-222-set-a-rollout-in-the-rule-form/plan.md), after a spike showed an
  integer percentage field hides other errors on `2.5`, so both new fields are text.
  As-built notes: the attribute's pattern and message repeat, since `validate` takes
  only literals; the form needs no `transform` change, since unrendered inputs aren't
  sent; and only a wrapper around the percentage input is narrow, so its error fits.
  `NewTargetingRule` gains `rollout_percentage` and `hash_attribute`, the form a
  rollout switch with both fields, and the flag page's sentence "to 25% of users by
  `id`". The seeder adds a 50% rule in development. 8 more tests, 152 in all, and a
  3-row `describeRollout` test, 57 in all. Checked in the built-in browser, light and
  dark. All seven gates pass. Tasks in
  [tasks.md](./cqr-222-set-a-rollout-in-the-rule-form/tasks.md).
- [CQR-223](https://linear.app/cqr/issue/CQR-223/change-a-rollouts-percentage-from-the-flag-page),
  folder
  [cqr-223-change-a-rollouts-percentage-from-the-flag-page/](./cqr-223-change-a-rollouts-percentage-from-the-flag-page/).
  Change a rollout's percentage from the flag page, step 4 of 4 for feature 4.
  **Status: implemented** on 2026-12-06, branch
  `feat/change-a-rollouts-percentage-from-the-flag-page`, stacked on
  `feat/set-a-rollout-in-the-rule-form`, merged as PR #21. No question round.
  Built as planned in
  [plan.md](./cqr-223-change-a-rollouts-percentage-from-the-flag-page/plan.md):
  `rules::rollout::update` on `PUT .../rules/{targeting_rule}/rollout` changes only
  the percentage, with a `NewRollout` using the rule form's pattern, and 404s for
  another flag's or environment's rule and for a rule without a rollout. A
  `RolloutControl` on `Flags/Show`, a percentage field and Save under each rollout
  rule, keeps its own errors. 6 more tests in `tests/targeting_rules.rs`, 158 in all,
  including widening over 1,000 ids through `evaluate`. Checked in the built-in
  browser, light and dark. All seven gates pass. Feature 4 is complete with this
  cycle. Tasks in
  [tasks.md](./cqr-223-change-a-rollouts-percentage-from-the-flag-page/tasks.md).
- [CQR-224](https://linear.app/cqr/issue/CQR-224/add-the-sdk-connections-table-and-sdkconnection-model),
  folder
  [cqr-224-add-the-sdk-connections-table-and-sdk-connection-model/](./cqr-224-add-the-sdk-connections-table-and-sdk-connection-model/).
  Add the sdk_connections table and SdkConnection model, step 1 of 7 for feature 5.
  **Status: implemented** on 2026-12-06, branch
  `feat/add-the-sdk-connections-table-and-sdk-connection-model`, stacked on
  `feat/change-a-rollouts-percentage-from-the-flag-page`, merged as PR #22. No question round: the
  decisions were settled with the feature 5 tickets and the
  [SDK Connections spec](https://claude.ai/artifact/X6zdPpjZAoaXRpZF5jkCaq). Built as
  planned in
  [plan.md](./cqr-224-add-the-sdk-connections-table-and-sdk-connection-model/plan.md):
  the `sdk_connections` table with a 64-character `name`, a cascading foreign key to
  `environments` and a unique `client_key`, and `SdkConnection`, the app's first model
  hook: `creating` sets the key to `sdk-` and 16 random letters and digits, replacing
  any key passed in. `SdkConnectionFactory` and `Environment::sdk_connections`. 7
  tests in `tests/sdk_connections.rs`, 165 in all. The Rust gates pass, and the
  frontend is unchanged. Tasks in
  [tasks.md](./cqr-224-add-the-sdk-connections-table-and-sdk-connection-model/tasks.md).
- [CQR-225](https://linear.app/cqr/issue/CQR-225/list-and-create-sdk-connections-at-sdk-connections),
  folder
  [cqr-225-list-and-create-sdk-connections/](./cqr-225-list-and-create-sdk-connections/).
  List and create SDK connections at `/sdk-connections`, step 2 of 7 for feature 5.
  **Status: implemented** on 2026-12-06, branch `feat/list-and-create-sdk-connections`,
  stacked on `feat/add-the-sdk-connections-table-and-sdk-connection-model`, merged as PR #23. No
  question round. Built per [plan.md](./cqr-225-list-and-create-sdk-connections/plan.md), with
  one as-built note: the browser pane denies the clipboard, which showed the copy
  button left a failed write unhandled, so it now reads "Couldn't copy".
  `sdk_connections::{index, create, store}`, a `NewSdkConnection` with no key field,
  the `SdkConnections/Index` and `Create` pages, a shared `CopyButton`, and a seeder
  that adds "Example web app" on `development`. The sidebar's SDK connections item
  works now. 9 more tests in `tests/sdk_connections.rs`, 174 in all. Checked in the
  built-in browser, light and dark. All seven gates pass. Tasks in
  [tasks.md](./cqr-225-list-and-create-sdk-connections/tasks.md).
- [CQR-226](https://linear.app/cqr/issue/CQR-226/show-rename-and-delete-an-sdk-connection),
  folder
  [cqr-226-show-rename-and-delete-an-sdk-connection/](./cqr-226-show-rename-and-delete-an-sdk-connection/).
  Show, rename and delete an SDK connection, step 3 of 7 for feature 5. **Status:
  implemented** on 2026-12-06, branch `feat/show-rename-and-delete-an-sdk-connection`,
  stacked on `feat/list-and-create-sdk-connections`, merged as PR #24. No question
  round. Built as planned in
  [plan.md](./cqr-226-show-rename-and-delete-an-sdk-connection/plan.md):
  `sdk_connections::{show, edit, update, destroy}` bound by `id`, an
  `EditSdkConnection` with only `name`, `store` and `update` landing on the
  connection's page, `SdkConnections/Show` with the key, Copy and the public-key note,
  and `SdkConnections/Edit` with a delete dialog. List rows link to the page, with
  Copy kept above the row's link. 8 more tests in `tests/sdk_connections.rs`, 182 in
  all. Checked in the built-in browser, light and dark. All seven gates pass. Tasks in
  [tasks.md](./cqr-226-show-rename-and-delete-an-sdk-connection/tasks.md).
- [CQR-229](https://linear.app/cqr/issue/CQR-229/serve-an-environments-flags-at-get-apisdkclient-key),
  folder
  [cqr-229-serve-an-environments-flags-at-the-sdk-endpoint/](./cqr-229-serve-an-environments-flags-at-the-sdk-endpoint/).
  Serve an environment's flags at `GET /api/sdk/{client_key}`, step 4 of 7 for feature
  5. **Status: implemented** on 2026-12-06, branch
  `feat/serve-an-environments-flags-at-get-api-sdk-client-key`, stacked on
  `feat/show-rename-and-delete-an-sdk-connection`, merged as PR #25. No question
  round. Built as planned in
  [plan.md](./cqr-229-serve-an-environments-flags-at-the-sdk-endpoint/plan.md):
  `definition` moved to `src/actions/flag_definitions.rs` beside `for_environment`,
  which loads every flag with one environment's row and rules in three queries,
  `evaluation::Payload` with features sorted by key, `sdk_payloads::show` bound by the
  client key behind `CacheHeaders` (public, 30 seconds, ETag and 304), and the
  Endpoint row with Copy on the connection page. `tests/fixtures/sdk-payload.json` for
  the TypeScript SDK. 9 more tests, 191 in all. As-built notes: the test host is
  `APP_URL`'s, the API already allows any origin, and the URL wraps on narrow screens.
  Checked with `curl` and in the built-in browser, light and dark. All seven gates
  pass. Tasks in
  [tasks.md](./cqr-229-serve-an-environments-flags-at-the-sdk-endpoint/tasks.md).
- [CQR-230](https://linear.app/cqr/issue/CQR-230/cache-the-sdk-payload-until-a-flag-changes),
  folder
  [cqr-230-cache-the-sdk-payload-until-a-flag-changes/](./cqr-230-cache-the-sdk-payload-until-a-flag-changes/).
  Cache the SDK payload until a flag changes, step 5 of 7 for feature 5. **Status:
  implemented** on 2026-12-06, branch `feat/cache-the-sdk-payload-until-a-flag-changes`,
  stacked on `feat/serve-an-environments-flags-at-get-api-sdk-client-key`, merged as
  PR #26. No question round. Built as planned in
  [plan.md](./cqr-230-cache-the-sdk-payload-until-a-flag-changes/plan.md):
  `cache::remember` under `sdk:payload:{environment_id}:{version}` for an hour, one
  `sdk:payload:version` counter, and 12 listeners on flag, environment, row and rule
  writes that bump it. Found while planning: the on/off toggle's `upsert` fires no
  events, so it bumps the counter itself. 10 more tests in `tests/sdk_payloads.rs`, 201
  in all. Checked on the dev server, with a SQL write proving the cache. All Rust gates
  pass. Tasks in
  [tasks.md](./cqr-230-cache-the-sdk-payload-until-a-flag-changes/tasks.md).
- [CQR-231](https://linear.app/cqr/issue/CQR-231/port-evaluate-to-the-typescript-sdk),
  folder
  [cqr-231-port-evaluate-to-the-typescript-sdk/](./cqr-231-port-evaluate-to-the-typescript-sdk/).
  Port evaluate to the TypeScript SDK, step 6 of 7 for feature 5. **Status:
  implemented** on 2026-12-06, branch `feat/port-evaluate-to-the-typescript-sdk`,
  stacked on `feat/cache-the-sdk-payload-until-a-flag-changes`, merged as PR #27. No
  question round. Built as planned in
  [plan.md](./cqr-231-port-evaluate-to-the-typescript-sdk/plan.md): the `sdk/`
  package `@rs-feature-flags/sdk`, `sdk/src/evaluate.ts` porting `src/evaluation.rs`
  with the same types, and `sdk/src/evaluate.test.ts` running both shared fixtures, 86
  tests. `npm run build` in `sdk/` writes `dist/` with declarations, and the package
  has no dependencies. As-built notes: the root include is `sdk/src/**/*.ts`, and the
  prototype check reads an inherited string. 143 Vitest tests in all. All seven gates
  pass. Tasks in
  [tasks.md](./cqr-231-port-evaluate-to-the-typescript-sdk/tasks.md).
- [CQR-233](https://linear.app/cqr/issue/CQR-233/load-flags-in-the-sdk-client), folder
  [cqr-233-load-flags-in-the-sdk-client/](./cqr-233-load-flags-in-the-sdk-client/).
  Load flags in the SDK client, step 7 of 7 for feature 5. **Status: implemented** on
  2026-12-06, branch `feat/load-flags-in-the-sdk-client`, stacked on
  `feat/port-evaluate-to-the-typescript-sdk`, merged as PR #28. No question round.
  Built as planned in [plan.md](./cqr-233-load-flags-in-the-sdk-client/plan.md):
  `createClient` with `load`, `refresh`, `evaluate`, `getValue` and `isOn`, an SDK-only
  `unknown` reason, and "Use it in your app" on the connection page with the key and
  `APP_URL`. 10 client tests, a 3-row `sdkSnippet` test and 1 Rust test, 156 Vitest
  and 202 Rust tests in all. The browser check matched the built SDK against "Test
  attributes" for four users. All seven gates pass. Feature 5 is complete, merged as PRs #22 to #28.
  Tasks in [tasks.md](./cqr-233-load-flags-in-the-sdk-client/tasks.md).
- [CQR-227](https://linear.app/cqr/issue/CQR-227/add-the-api-keys-table-and-apikey-model),
  folder
  [cqr-227-add-the-api-keys-table-and-api-key-model/](./cqr-227-add-the-api-keys-table-and-api-key-model/).
  Add the api_keys table and ApiKey model, step 1 of 3 for feature 6, Server-side
  evaluation API. **Status: implemented** on 2026-12-06, branch
  `feat/add-the-api-keys-table-and-api-key-model`, cut from
  `feat/load-flags-in-the-sdk-client`, merged as PR #29. No question round: the
  ticket's decisions were confirmed when the feature 6 tickets were written. Built as
  planned in
  [plan.md](./cqr-227-add-the-api-keys-table-and-api-key-model/plan.md): the `api_keys`
  table with a unique 64-character `secret_hash` and an 8-character `prefix`, the
  `ApiKey` model with `#[serde(skip)]` on the hash, `ApiKey::issue`, which returns the
  `sk_` secret once, `ApiKey::find_by_secret`, and `ApiKeyFactory`. Adds the `sha2`
  and `hex` crates. 9 tests in `tests/api_keys.rs`, 211 in all. All seven gates pass.
  Tasks in [tasks.md](./cqr-227-add-the-api-keys-table-and-api-key-model/tasks.md).
- [CQR-228](https://linear.app/cqr/issue/CQR-228/list-create-and-delete-api-keys-at-api-keys),
  folder
  [cqr-228-list-create-and-delete-api-keys/](./cqr-228-list-create-and-delete-api-keys/).
  List, create and delete API keys at `/api-keys`, step 2 of 3 for feature 6.
  **Status: implemented** on 2026-12-06, branch `feat/list-create-and-delete-api-keys`,
  stacked on `feat/add-the-api-keys-table-and-api-key-model`, merged as PR #30. No
  question round. Built as planned in [plan.md](./cqr-228-list-create-and-delete-api-keys/plan.md):
  `api_keys::index`, `create`, `store` and `destroy`, the `NewApiKey` input, and the
  `ApiKeys/Index` and `ApiKeys/Create` pages. `store` flashes the new secret with
  `inertia::flash`, and the list shows it once in a callout with Copy. Each row has
  Delete behind a dialog that names the environment. The sidebar's API keys item works
  now, so no item 404s. 8 more tests in `tests/api_keys.rs`, 219 in all. Checked in the
  built-in browser at 1280 and 375 px, light and dark, on this worktree's own server
  on port 8010. One as-built note: the callout lasts until the next visit. All seven
  gates pass. Tasks in
  [tasks.md](./cqr-228-list-create-and-delete-api-keys/tasks.md).
- [CQR-232](https://linear.app/cqr/issue/CQR-232/evaluate-every-flag-at-post-apievaluations),
  folder
  [cqr-232-evaluate-every-flag-at-post-api-evaluations/](./cqr-232-evaluate-every-flag-at-post-api-evaluations/).
  Evaluate every flag at `POST /api/evaluations`, step 3 of 3 for feature 6.
  **Status: implemented** on 2026-12-06, branch
  `feat/evaluate-every-flag-at-post-api-evaluations`, stacked on
  `feat/list-create-and-delete-api-keys`, squash-merged as PR #31. No question round. Built as planned in
  [plan.md](./cqr-232-evaluate-every-flag-at-post-api-evaluations/plan.md): the
  `ApiKeys` request guard over `Authorization: Bearer`, `ApiKey: Authenticatable`,
  `POST /api/evaluations` behind `Authenticate::via::<ApiKeys>()`, and
  `evaluations::store`, which runs every flag of the key's environment through
  `evaluate`. The `api` group answers in JSON whatever the `Accept` header, so a bad
  key is a JSON 401 and bad `attributes` a JSON 422 with no middleware of ours. The
  new-key callout gains a `curl` call with Copy, from `evaluationCurl` and the
  `app_url` prop. 9 tests in `tests/api_evaluations.rs` and 1 in `tests/api_keys.rs`,
  229 in all, and a 3-row `evaluationCurl` test, 159 Vitest tests. Checked by hand on
  port 8010: the callout's command, run unchanged, returned the seeded `development`
  flags, and a wrong, missing or deleted key got the 401. All seven gates pass.
  Feature 6 is complete. Tasks in
  [tasks.md](./cqr-232-evaluate-every-flag-at-post-api-evaluations/tasks.md).
- [CQR-234](https://linear.app/cqr/issue/CQR-234/add-a-role-to-every-user), folder
  [cqr-234-add-a-role-to-every-user/](./cqr-234-add-a-role-to-every-user/).
  Add a role to every user, step 1 of 10 for feature 7, Projects and roles.
  **Status: implemented** on 2026-12-07, branch `feat/add-a-role-to-every-user`, cut
  from `main` after feature 6's squash merges, in review as PR #32. No question round. Built as planned in
  [plan.md](./cqr-234-add-a-role-to-every-user/plan.md): `users.role`, default
  `viewer`, with existing users set to `admin` in the same migration, the `Role` enum
  with `can_edit` and `is_admin`, factory states, `role` in `auth.user`, and an editor
  and a viewer in the seeder. 7 tests in `tests/users.rs`, 236 in all. The migration
  ran on the local database, where the existing user came out an admin. All seven
  gates pass. Tasks in [tasks.md](./cqr-234-add-a-role-to-every-user/tasks.md).
- [CQR-235](https://linear.app/cqr/issue/CQR-235/make-viewers-read-only), folder
  [cqr-235-make-viewers-read-only/](./cqr-235-make-viewers-read-only/).
  Make viewers read-only, step 2 of 10 for feature 7. **Status: implemented** on
  2026-12-07, branch `feat/make-viewers-read-only`, stacked on
  `feat/add-a-role-to-every-user`, in review as PR #33. No question round. Built per
  [plan.md](./cqr-235-make-viewers-read-only/plan.md): `FlagPolicy`,
  `EnvironmentPolicy`, `SdkConnectionPolicy` and `ApiKeyPolicy`, a check on all 17
  writes and 9 form pages, `auth.can`, and pages that hide what a role can't use. One
  as-built delta: `ApiKeyPolicy` has no `update`, since nothing edits a key. 9 tests in
  `tests/roles.rs`, 245 in all. The browser check signed in as each seeded role at
  375 px and 1280 px, light and dark. All seven gates pass. Tasks in
  [tasks.md](./cqr-235-make-viewers-read-only/tasks.md).
- [CQR-236](https://linear.app/cqr/issue/CQR-236/protect-production-from-editors),
  folder
  [cqr-236-protect-production-from-editors/](./cqr-236-protect-production-from-editors/).
  Protect production from editors, step 3 of 10 for feature 7. **Status:
  implemented** on 2026-12-07, branch `feat/protect-production-from-editors`, stacked
  on `feat/make-viewers-read-only`, in review as PR #34. No question round. Built as
  planned in [plan.md](./cqr-236-protect-production-from-editors/plan.md):
  `environments.protected`, a switch on both environment forms and a lock badge in the
  list, `FlagPolicy::update_environment` on the six environment writes and two rule
  form pages, `changeable_environments` on the flag page with a lock line for editors,
  and `production` protected in the seeder. One known gap, recorded in
  `architecture.md`: an editor still edits a flag's default value or deletes it. 10
  tests, 255 in all. All seven gates pass. Tasks in
  [tasks.md](./cqr-236-protect-production-from-editors/tasks.md).
- [CQR-237](https://linear.app/cqr/issue/CQR-237/manage-users-at-users), folder
  [cqr-237-manage-users/](./cqr-237-manage-users/). Manage users at `/users`, step 4 of
  10 for feature 7. **Status: implemented** on 2026-12-07, branch `feat/manage-users`,
  stacked on `feat/protect-production-from-editors`, in review as PR #35. No question
  round. Built per [plan.md](./cqr-237-manage-users/plan.md): `UserPolicy`, `User::is_last_admin` with a
  row lock inside the write's transaction, the `users` handler, `auth.can.manage_users`
  and an admin-only Users link, and `Users/Index` with a role select and a Remove
  dialog. One as-built delta: the page came with task 1, since the list test needs its
  file. 9 tests in `tests/users.rs`, 264 in all. All seven gates pass. Tasks in
  [tasks.md](./cqr-237-manage-users/tasks.md).
- [CQR-238](https://linear.app/cqr/issue/CQR-238/invite-a-user-from-users), folder
  [cqr-238-invite-a-user/](./cqr-238-invite-a-user/). Invite a user from `/users`, step
  5 of 10 for feature 7. **Status: implemented** on 2026-12-07, branch
  `feat/invite-a-user`, stacked on `feat/manage-users`, in review as PR #36. No
  question round. Built per
  [plan.md](./cqr-238-invite-a-user/plan.md): the `invitations` table holding a token's
  SHA-256 only, `Invitation::issue`, `is_pending` and `find_pending`,
  `InvitationPolicy`, the `invitations` handler, `Invitations/Create`, and on
  `Users/Index` the link's one-time callout and pending invitations with Revoke. Two
  as-built deltas: `inviter` is `BelongsTo<Option<User>>` for the nullable column, and
  the "Actions" headers on `/users` are `relative` so the page fits 375 px. 14 tests
  in `tests/invitations.rs`, 278 in all. All seven gates pass. Tasks in
  [tasks.md](./cqr-238-invite-a-user/tasks.md).
- [CQR-239](https://linear.app/cqr/issue/CQR-239/accept-an-invitation-and-set-a-password),
  folder [cqr-239-accept-an-invitation/](./cqr-239-accept-an-invitation/). Accept an
  invitation and set a password, step 6 of 10 for feature 7. **Status: implemented**
  on 2026-12-07, branch `feat/accept-an-invitation`, stacked on `feat/invite-a-user`,
  in review as PR #37. No question round. Built per [plan.md](./cqr-239-accept-an-invitation/plan.md): the
  `invitation_acceptances` handler for guests, `Invitations/Accept`, one transaction
  that creates the user and marks the invitation accepted, then sign-in. Two as-built
  deltas, both the plan's named risks: the routes use `{invitation}` for the token,
  since the router allows one parameter name per position, and a dead link is a
  `NoLongerValid` error that `src/app.rs` renders on the `Error` page with its
  message, since a 404 page otherwise shows only "Not Found". `find_pending` takes a
  row lock. 7 tests in `tests/invitations.rs`, 285 in all. All seven gates pass. Tasks
  in [tasks.md](./cqr-239-accept-an-invitation/tasks.md).
- [CQR-240](https://linear.app/cqr/issue/CQR-240/add-the-projects-table-and-project-model),
  folder [cqr-240-add-the-projects-table/](./cqr-240-add-the-projects-table/). Add the
  projects table and Project model, step 7 of 10 for feature 7. **Status:
  implemented** on 2026-12-09, branch `feat/add-the-projects-table`, stacked on
  `feat/accept-an-invitation`, in review as PR #38. No question round. Built per
  [plan.md](./cqr-240-add-the-projects-table/plan.md) with no as-built deltas: the
  `projects` table, `flags.project_id` refusing a used project's delete, `Project` with
  `flags`, `Flag::project`, `ProjectFactory`, and a `projects` seeder whose `checkout`
  holds `checkout-redesign`. 8 tests in `tests/projects.rs`, 293 in all. All seven
  gates pass. Tasks in [tasks.md](./cqr-240-add-the-projects-table/tasks.md).
- [CQR-241](https://linear.app/cqr/issue/CQR-241/list-create-edit-and-delete-projects-at-projects),
  folder [cqr-241-manage-projects/](./cqr-241-manage-projects/). List, create, edit and
  delete projects at `/projects`, step 8 of 10 for feature 7. **Status: implemented**
  on 2026-12-09, branch `feat/manage-projects`, stacked on
  `feat/add-the-projects-table`, in review as PR #39. No question round. Built per
  [plan.md](./cqr-241-manage-projects/plan.md) with no as-built deltas:
  `ProjectPolicy`, `auth.can.manage_projects`, the `projects` handler, `Projects/Index`
  with each count linking to `/flags?project={key}`, `Projects/Create`,
  `Projects/Edit` whose delete dialog lists what blocks it, and Projects in the
  sidebar. The plan's risk didn't happen: a `relative` count link sits above the row
  link. 14 new tests in `tests/projects.rs`, 22 there and 307 in all. All seven gates
  pass. Tasks in
  [tasks.md](./cqr-241-manage-projects/tasks.md).
- [CQR-242](https://linear.app/cqr/issue/CQR-242/put-flags-in-projects-and-filter-the-flags-list),
  folder [cqr-242-flags-in-projects/](./cqr-242-flags-in-projects/). Put flags in
  projects and filter the flags list, step 9 of 10 for feature 7. **Status:
  implemented** on 2026-12-09, branch `feat/flags-in-projects`, stacked on
  `feat/manage-projects`, in review as PR #40. No question round. Built per
  [plan.md](./cqr-242-flags-in-projects/plan.md): `project_id` on both flag inputs,
  `FlagFilter` with `none` and `has_where`, the filter select, the Project column, the
  filtered empty states, the project under the flag page's title, and `none` reserved
  as a project key. Neither named risk happened. One as-built delta: the select is a
  shared `components/project-select.tsx`. 8 new tests in `tests/flags.rs`, 315 in
  all. All seven gates pass. Tasks in
  [tasks.md](./cqr-242-flags-in-projects/tasks.md).
- [CQR-243](https://linear.app/cqr/issue/CQR-243/limit-an-sdk-connection-or-api-key-to-one-project),
  folder [cqr-243-scope-connections-and-keys/](./cqr-243-scope-connections-and-keys/).
  Limit an SDK connection or API key to one project, step 10 of 10 for feature 7.
  **Status: implemented** on 2026-12-09, branch `feat/scope-connections-and-keys`,
  stacked on `feat/flags-in-projects`, in review as PR #41. No question round. Built
  per [plan.md](./cqr-243-scope-connections-and-keys/plan.md): `project_id` on both
  tables and create forms, `for_environment` filtered by project, the payload cache
  key with `all` or the project's id, the project badge on both lists, and a delete
  refused with every use named. The named risk didn't happen: the test cache keeps
  payloads between requests. As-built deltas: `for_environment` takes the
  `project_id`, the "cache apart" test became assertions in the scoped payload test,
  and `/api-keys` now fits at 375 px, closing the gap from CQR-238. 14 new tests, 329
  in all. All seven gates pass. Tasks in
  [tasks.md](./cqr-243-scope-connections-and-keys/tasks.md).
- [CQR-244](https://linear.app/cqr/issue/CQR-244/add-flag-revisions-and-read-live-state-from-the-published-one),
  folder [cqr-244-add-flag-revisions/](./cqr-244-add-flag-revisions/). Add flag
  revisions and read live state from the published one, step 1 of 6 for feature 8.
  **Status: implemented** on 2026-12-10, branch `feat/add-flag-revisions`, cut from
  `feat/scope-connections-and-keys` at `ca0c51d`, the tip of feature 7's single PR
  #42, which the PR targets. No question round. Built per
  [plan.md](./cqr-244-add-flag-revisions/plan.md): `flag_revisions`, the live pointer,
  `flag_revision_id` on rows, `origin_id` on rules filled by a trigger, a backfill to
  revision 1, `create_first` on every new flag, and every live read and write moved onto
  the published revision. The plan's two risks didn't happen: `create!` reads the
  trigger's `origin_id` back, and deleting a flag cascades past its own pointer.
  As-built deltas: pointing a new flag at revision 1 is a query update keeping
  `updated_at`, since a model update refreshed it; `Flag::live_rows()` reads the
  loaded live revision's rows; the PR stacks on #42, since #32 to #41 were closed in
  its favor. The backfill left three scratch payloads and two local ones byte for byte
  the same. 12 new tests, 341 in all. All seven gates pass. Tasks in
  [tasks.md](./cqr-244-add-flag-revisions/tasks.md).
- [CQR-245](https://linear.app/cqr/issue/CQR-245/send-every-flag-change-to-a-draft),
  folder [cqr-245-send-changes-to-drafts/](./cqr-245-send-changes-to-drafts/). Send
  every flag change to a draft, step 2 of 6 for feature 8. **Status: implemented** on
  2026-12-10, branch `feat/send-changes-to-drafts`, stacked on
  `feat/add-flag-revisions` (PR #43). No question round. Built per
  [plan.md](./cqr-245-send-changes-to-drafts/plan.md): `revisions::draft` opening one
  shared draft as a copy, `copy_in` finding a stale rule's copy by origin, every write
  handler in a transaction on the draft, payload listeners skipping draft rows,
  `FlagPolicy::update_environment` dropped, Discard at `DELETE
  /flags/{flag}/revisions/{number}`, and the banner, tabs and per-tab Test attributes.
  The plan's risks didn't bite: 20 older tests now read the draft through small helpers.
  As-built deltas: `revisions::diff` and its `Snapshot`s were built here for the
  banner's count, so CQR-246 reuses them; `revisions::current` joined the plan's
  functions; "Review and publish" waits for CQR-246's page; Test attributes hides
  results from the other tab. 16 more tests on balance, 357 in all. All seven gates pass. Tasks in
  [tasks.md](./cqr-245-send-changes-to-drafts/tasks.md).
- [CQR-246](https://linear.app/cqr/issue/CQR-246/review-and-publish-a-draft), folder
  [cqr-246-review-and-publish/](./cqr-246-review-and-publish/). Review and publish a
  draft, step 3 of 6 for feature 8. **Status: implemented** on 2026-12-10, branch
  `feat/review-and-publish`, stacked on `feat/send-changes-to-drafts` (PR #44). No
  question round. Built per [plan.md](./cqr-246-review-and-publish/plan.md):
  `revisions::reached` and `review`, `FlagPolicy::publish` taking the protected
  environments reached, `revisions::publish` in one transaction and one bump, the
  publications handler, and the review page with shared rule sentence, discard and
  status badge components. Neither planned risk happened: the policy takes a slice, and
  the row lock serializes publishes. As-built deltas: `diff` came from CQR-245, so this
  cycle ran about an hour under the ticket; `PublishRevision` authorizes itself, so a
  viewer gets a 403 before any 404 or 422; viewers get "Review changes" on the banner;
  `RevisionStatusBadge` is ready for CQR-247. 10 more cargo tests, 367 in all, and 10
  Vitest rows, 170 in all. All seven gates pass. Tasks in
  [tasks.md](./cqr-246-review-and-publish/tasks.md).
- [CQR-247](https://linear.app/cqr/issue/CQR-247/browse-past-revisions-and-restore-one),
  folder [cqr-247-history-and-restore/](./cqr-247-history-and-restore/). Browse past
  revisions and restore one, step 4 of 6 for feature 8. **Status: implemented** on
  2026-12-10, branch `feat/history-and-restore`, stacked on `feat/review-and-publish`
  (PR #45). No question round. Built per
  [plan.md](./cqr-247-history-and-restore/plan.md): `base_of` and `summarize`, the
  history page, Restore through `open_copy` shared with `draft`, and the flag page's
  live revision link. The planned risk didn't happen: CQR-246's tests still compare the
  open draft with live. As-built deltas: the history sends lean rows; `lock` is shared
  by draft, restore and publish; the browser check made names, comments and summaries
  wrap, and dropped the wrong "someone since removed" for a backfilled revision 1. 8
  more tests, 375 in all. All seven gates pass. Tasks in
  [tasks.md](./cqr-247-history-and-restore/tasks.md).
- [CQR-248](https://linear.app/cqr/issue/CQR-248/record-every-admin-change-in-an-audit-log),
  folder [cqr-248-record-audit-events/](./cqr-248-record-audit-events/). Record every
  admin change in an audit log, step 5 of 6 for feature 8. **Status: implemented** on
  2026-12-10, branch `feat/record-audit-events`, stacked on `feat/history-and-restore`
  (PR #46). No question round. Built per
  [plan.md](./cqr-248-record-audit-events/plan.md): `audit_events`, `AuditEvent`,
  `audit::record` with `Audited` and `changes`, and a record in every admin write.
  The planned risk didn't happen: `#[model]` takes `created_at` alone. As-built
  deltas: a restore records `revision.restored` only, not a `revision.opened` too; an
  update that changes nothing records nothing; publishing wraps `revisions::publish`
  in an outer transaction, which nests. 9 tests, 384 in all. The cargo gates pass,
  and the npm ones too, with no frontend change. Tasks in
  [tasks.md](./cqr-248-record-audit-events/tasks.md).
- [CQR-249](https://linear.app/cqr/issue/CQR-249/show-the-audit-log-at-audit-log),
  folder [cqr-249-audit-log-page/](./cqr-249-audit-log-page/). Show the audit log at
  `/audit-log`, step 6 of 6 for feature 8. **Status: implemented** on 2026-12-10,
  branch `feat/audit-log-page`, stacked on `feat/record-audit-events` (PR #47). No
  question round. Built per [plan.md](./cqr-249-audit-log-page/plan.md):
  `audit_events::index` with its filter and links, `recent_events` on the flag page,
  `describeEvent`, the page, the sidebar item and Recent changes. As-built deltas:
  `?flag=` matches the label, so a deleted flag's events still turn up; links come
  from one `existing!` query per subject type; `components/event-sentence.tsx` renders
  sentences for both pages. 5 more cargo tests, 389 in all, and 32 Vitest rows, 202 in
  all. All seven gates pass. This ends feature 8: CQR-244 to CQR-249 are PRs #43 on,
  each against the one before it, the first against #42. Tasks in
  [tasks.md](./cqr-249-audit-log-page/tasks.md).
  Feature 7 was squash-merged into `main` as #42, and feature 8 as #43 to #48.
- [CQR-250](https://linear.app/cqr/issue/CQR-250/add-the-saved-groups-table-and-savedgroup-model),
  folder [cqr-250-add-the-saved-groups-table/](./cqr-250-add-the-saved-groups-table/).
  Add the `saved_groups` table and `SavedGroup` model, step 1 of 5 for feature 9.
  **Status: implemented** on 2026-12-10, branch `feat/add-the-saved-groups-table`, cut
  from `main` after features 7 and 8 merged. No question round. Built per
  [plan.md](./cqr-250-add-the-saved-groups-table/plan.md): the table, `SavedGroup`
  with `GroupKind`, `SavedGroupPolicy`, the factory's `ids()` and `conditions()`
  states, and the `saved_groups` seeder's `beta-testers` and `internal-staff`. The
  planned risk didn't happen: `#[default]` works on the `Json` lists. As-built deltas:
  each seeded group has a description; the gates build into `target/claude`, since
  the dev server holds `target/debug`'s binary open. 5 tests, 394 in all. All seven
  gates pass. In review as PR #49, against `main`. Tasks in
  [tasks.md](./cqr-250-add-the-saved-groups-table/tasks.md).
- [CQR-251](https://linear.app/cqr/issue/CQR-251/list-create-edit-and-delete-saved-groups-at-saved-groups),
  folder [cqr-251-manage-saved-groups/](./cqr-251-manage-saved-groups/). List, create,
  edit and delete saved groups at `/saved-groups`, step 2 of 5 for feature 9.
  **Status: implemented** on 2026-12-11, branch `feat/manage-saved-groups`, stacked on
  `feat/add-the-saved-groups-table` (PR #49). No question round. Built per
  [plan.md](./cqr-251-manage-saved-groups/plan.md): the `saved_groups` handler,
  `SavedGroup::uses`, the audit subject and its link, `manage_saved_groups`, the shared
  `ConditionEditor`, `SavedGroupForm` and the three pages. Neither planned risk
  happened: `json_contains` takes a list of objects, and `values!` binds JSON into
  `jsonb`. As-built deltas: IDs over 255 characters are refused too; the editor's list
  error is a plain alert, since `ErrorMessage` throws outside a `Field`, a bug the rule
  form had but couldn't reach; Used by, its dialog and the refused alert were checked
  in the browser with sample props, as no rule can name a group before CQR-253. 14
  cargo tests, 408 in all, and 15 Vitest rows, 217 in all. All seven gates pass. In
  review as PR #50, against `feat/add-the-saved-groups-table`. Tasks in
  [tasks.md](./cqr-251-manage-saved-groups/tasks.md).
- [CQR-252](https://linear.app/cqr/issue/CQR-252/evaluate-rules-that-use-saved-groups),
  folder [cqr-252-evaluate-saved-groups/](./cqr-252-evaluate-saved-groups/). Evaluate
  rules that use saved groups, step 3 of 5 for feature 9. **Status: implemented** on
  2026-12-11, branch `feat/evaluate-saved-groups`, stacked on
  `feat/manage-saved-groups` (PR #50). No question round. Built per
  [plan.md](./cqr-252-evaluate-saved-groups/plan.md): the four `Operator` variants,
  `GroupDefinition` and `SavedGroups`, `evaluate`'s third input,
  `flag_definitions::saved_groups`, the payload's `saved_groups` and the listeners.
  Neither planned risk happened: the fixture's ID lists are sorted, and rules with
  group operators load as models, so the CQR-251 tests now write them that way.
  As-built deltas: the payload's field landed with task 2, not task 1, so task 1's
  round-trip tests kept passing; Test attributes loads one set of groups for every
  environment. 8 cargo tests and 25 fixture cases, 416 in all; Vitest stays at 217,
  as the SDK skips the group cases until CQR-254. All seven gates pass. In review as
  PR #51, against `feat/manage-saved-groups`. Tasks in
  [tasks.md](./cqr-252-evaluate-saved-groups/tasks.md).
- [CQR-253](https://linear.app/cqr/issue/CQR-253/use-saved-groups-in-the-rule-form-and-on-the-flag-page),
  folder [cqr-253-use-saved-groups-in-rules/](./cqr-253-use-saved-groups-in-rules/).
  Use saved groups in the rule form and on the flag page, step 4 of 5 for feature 9.
  **Status: implemented** on 2026-12-11, branch `feat/use-saved-groups-in-rules`,
  stacked on `feat/evaluate-saved-groups` (PR #51). No question round. Built per
  [plan.md](./cqr-253-use-saved-groups-in-rules/plan.md): `group_kind` and
  `reads_attribute`, the implicit `AttributeRequired` and `HasValues`, the group lookup
  in `FitsOperator`, `GroupSummary::all` and `named_in`, the editor's group select and
  the linked sentences. Neither planned risk happened: implicit rules run on list items
  and read the item's operator, and a blank attribute decodes as `None`. As-built
  deltas: `Condition::group_key` now serves `flag_definitions` too; the review page
  keeps reading keys, as the ticket names only the flag page; CQR-252's nesting test
  names a group of each operator's kind, since the kind check runs first. 5 cargo
  tests, 421 in all, and 13 Vitest rows, 230 in all. Checked in the browser on the
  running server at 375 and 1280 px, light and dark, with the test draft discarded.
  All seven gates pass. In review as PR #52, against `feat/evaluate-saved-groups`.
  Tasks in [tasks.md](./cqr-253-use-saved-groups-in-rules/tasks.md).
- [CQR-254](https://linear.app/cqr/issue/CQR-254/port-saved-groups-to-the-typescript-sdk),
  folder [cqr-254-evaluate-saved-groups-in-the-sdk/](./cqr-254-evaluate-saved-groups-in-the-sdk/).
  Port saved groups to the TypeScript SDK, step 5 of 5 for feature 9. **Status:
  implemented** on 2026-12-11, branch `feat/evaluate-saved-groups-in-the-sdk`, stacked
  on `feat/use-saved-groups-in-rules` (PR #52). No question round. Built per
  [plan.md](./cqr-254-evaluate-saved-groups-in-the-sdk/plan.md): the four operators,
  `SavedGroup` and `SavedGroups`, `evaluate`'s third input, the client's groups and
  0.2.0. The planned risk didn't happen: each load parses new lists, so the `WeakMap`
  never serves an old set. As-built deltas: none. 30 Vitest rows, 260 in all; cargo
  test stays at 421. All seven gates pass. In review as PR #53, against
  `feat/use-saved-groups-in-rules`. Tasks in
  [tasks.md](./cqr-254-evaluate-saved-groups-in-the-sdk/tasks.md).
- Feature 9's five PRs, #49 to #53, were squash-merged into `main` on 2026-12-11,
  bottom-up, each next branch first retargeted to `main`. CQR-250 to CQR-254 are Done.
- [CQR-255](https://linear.app/cqr/issue/CQR-255/add-the-attributes-table-and-attribute-model),
  folder [cqr-255-add-the-attributes-table/](./cqr-255-add-the-attributes-table/).
  Add the `attributes` table and `Attribute` model, step 1 of 4 for feature 10.
  **Status: implemented** on 2026-12-11, branch `feat/add-the-attributes-table`, cut
  from `main` after feature 9 merged. No question round. Built per
  [plan.md](./cqr-255-add-the-attributes-table/plan.md): the table, `Attribute` with
  `DataType`, `AttributePolicy`, the factory's four type states plus `identifier()` and
  `archived()`, and the `attributes` seeder's five. The planned risk didn't happen: a
  variant named `Enum` derives fine. As-built deltas: a seventh test checks the
  identifier and archived states; each seeded attribute has a description. 7 tests, 428
  in all. All seven gates pass. In review as PR #54, against `main`. Tasks in
  [tasks.md](./cqr-255-add-the-attributes-table/tasks.md).
- [CQR-256](https://linear.app/cqr/issue/CQR-256/list-create-edit-and-archive-attributes-at-attributes),
  folder [cqr-256-manage-attributes/](./cqr-256-manage-attributes/).
  List, create, edit and archive attributes at `/attributes`, step 2 of 4 for feature 10.
  **Status: implemented** on 2026-12-11, branch `feat/manage-attributes`, cut from
  `feat/add-the-attributes-table`. No question round. Built per
  [plan.md](./cqr-256-manage-attributes/plan.md): `AttributeUse` over live and draft
  rules and saved groups, the handler with its six routes, the audit subject and link,
  `manage_attributes`, the form, the three pages and the sidebar entry. Neither planned
  risk happened: a dotted key binds in every route, and the list row flattens. As-built
  deltas: the pages landed as bare headings with the handler, since the Inertia
  component check needs a file; the refusal's phrase has a unit test. 14 tests, 442 in
  all; 12 Vitest rows, 272 in all. All seven gates pass. In review as PR #55, against
  `feat/add-the-attributes-table`. Tasks in
  [tasks.md](./cqr-256-manage-attributes/tasks.md).
- [CQR-257](https://linear.app/cqr/issue/CQR-257/build-rules-from-the-attribute-schema),
  folder [cqr-257-build-rules-from-attributes/](./cqr-257-build-rules-from-attributes/).
  Build rules from the attribute schema, step 3 of 4 for feature 10.
  **Status: implemented** on 2026-12-11, branch `feat/build-rules-from-attributes`, cut
  from `feat/manage-attributes`. No question round. Built per
  [plan.md](./cqr-257-build-rules-from-attributes/plan.md): the operator table on
  `DataType` and `Attribute`, the four schema rules, dotted attribute names, the
  `attributes` props, the typed condition editor, the identifier selects and the flag
  page's note. None of the three planned risks happened. As-built deltas: the
  identifier select is its own component; enum and boolean selects keep a saved value
  outside their choices. 11 tests, 453 in all; 15 Vitest rows, 287 in all. All seven
  gates pass. In review as PR #56, against `feat/manage-attributes`. Tasks in
  [tasks.md](./cqr-257-build-rules-from-attributes/tasks.md).
- [CQR-258](https://linear.app/cqr/issue/CQR-258/fill-test-attributes-from-the-schema),
  folder [cqr-258-fill-test-attributes/](./cqr-258-fill-test-attributes/).
  Fill Test attributes from the schema, step 4 of 4 for feature 10.
  **Status: implemented** on 2026-12-11, branch `feat/fill-test-attributes-from-schema`,
  cut from `feat/build-rules-from-attributes` (PR #56). No question round. Built per
  [plan.md](./cqr-258-fill-test-attributes/plan.md): `attributesFromFields` and
  `fieldsFromAttributes`, and `TestAttributesInput` with Fields and Edit as JSON tabs.
  No server change. The kept-state risk didn't happen. As-built deltas, from the
  browser check: switching tabs clears the server's error, and a key the fields send
  isn't named as left in the JSON. 1 test, 454 in all; 30 Vitest rows, 317 in all.
  All seven gates pass. In review as PR #57, against `feat/build-rules-from-attributes`.
  Tasks in [tasks.md](./cqr-258-fill-test-attributes/tasks.md).
- Feature 10's four PRs, #54 to #57, were squash-merged into `main` on 2026-12-11,
  bottom-up, each next branch first retargeted to `main`. CQR-255 to CQR-258 are Done.
- [CQR-259](https://linear.app/cqr/issue/CQR-259/stream-payload-changes-at-get-apisdkclient-keystream),
  folder [cqr-259-stream-payload-changes/](./cqr-259-stream-payload-changes/).
  Stream payload changes at `GET /api/sdk/{client_key}/stream`, step 1 of 4 for
  feature 11.
  **Status: implemented** on 2026-12-11, merged into `main` as PR #58 on 2026-12-11, branch `feat/stream-payload-changes`, cut from
  `main` after feature 10 merged. No question round. Built per
  [plan.md](./cqr-259-stream-payload-changes/plan.md): `payload` and `etag` split out
  of the payload handler, the `PayloadWatch` singleton and its once-a-second
  `watch-sdk-payloads` tick, the `sdk_streams::show` event stream, and the Payload URL
  and Stream URL rows. None of the three planned risks happened. As-built deltas:
  tokio gains its `sync` feature; the hour test's 59-minute half moved to task 2; the
  Stream URL row carries a line on what it sends. 12 tests, 466 in all; Vitest stays
  at 317. All seven gates pass. Tasks in
  [tasks.md](./cqr-259-stream-payload-changes/tasks.md).
- [CQR-260](https://linear.app/cqr/issue/CQR-260/subscribe-to-changes-in-the-sdk-client),
  folder [cqr-260-sdk-subscribe-to-changes/](./cqr-260-sdk-subscribe-to-changes/).
  Subscribe to changes in the SDK client, step 2 of 4 for feature 11.
  **Status: implemented** on 2026-12-11, merged into `main` as PR #59 on 2026-12-11, branch `feat/sdk-subscribe-to-changes`, cut
  from `feat/stream-payload-changes`. No question round. Built per
  [plan.md](./cqr-260-sdk-subscribe-to-changes/plan.md): `streaming` and an injectable
  `EventSource`, `update` holding the body's text and the ETag, `refresh` past the
  browser's cache, a one-at-a-time `sync`, `subscribe` and `close`, `etag` exposed to
  other origins, and the streaming snippet. None of the three planned risks happened.
  As-built deltas: `exposed_headers` takes `header::ETAG`; `sync` resets in a `finally`
  so a throwing listener doesn't stop later refreshes. Checked end to end with
  `node --experimental-eventsource` against the dev server: each publish reached a
  subscriber in under a second. 16 Vitest tests, 333 in all; 1 Rust test, 467 in all.
  All seven gates pass. Tasks in [tasks.md](./cqr-260-sdk-subscribe-to-changes/tasks.md).
- [CQR-261](https://linear.app/cqr/issue/CQR-261/add-webhooks-at-webhooks),
  folder [cqr-261-add-webhooks/](./cqr-261-add-webhooks/).
  Add webhooks at `/webhooks`, step 3 of 4 for feature 11.
  **Status: implemented** on 2026-12-11, merged into `main` as PR #60 on 2026-12-11, branch `feat/add-webhooks`, cut from
  `feat/sdk-subscribe-to-changes`. No question round. Built per
  [plan.md](./cqr-261-add-webhooks/plan.md): the `webhooks` table and `Webhook` with an
  encrypted `whsec_` secret, admin-only list, create, page, edit, delete and Rotate,
  `LocalOrHttps` for the URL, the four audit actions without the secret, and the
  `manage_webhooks` sidebar link. Neither planned risk happened: `create!` takes the
  plain secret, and the form's ticked `events[]` boxes arrive as a list, as a form
  test and the browser check show. As-built deltas: `WebhookEvent` derives `Enum`; an
  unknown event reports under `events.0`; the sidebar's `adminOnly` became `can`; the
  sentence suite's unknown-action row moved to `experiment.created`. 18 Rust tests in
  `tests/webhooks.rs` and 1 in `tests/audit_log.rs`, 486 in all; 4 Vitest rows, 337 in
  all. All seven gates pass. Tasks in [tasks.md](./cqr-261-add-webhooks/tasks.md).
- [CQR-262](https://linear.app/cqr/issue/CQR-262/deliver-webhooks-with-signatures-and-retries),
  folder [cqr-262-deliver-webhooks/](./cqr-262-deliver-webhooks/).
  Deliver webhooks with signatures and retries, step 4 of 4 for feature 11.
  **Status: implemented** on 2026-12-11, merged into `main` as PR #61 on 2026-12-11, branch `feat/deliver-webhooks`, cut from
  `feat/add-webhooks`. No question round. Built per
  [plan.md](./cqr-262-deliver-webhooks/plan.md): the `webhook_deliveries` table, the
  Standard Webhooks signature, the `DeliverWebhook` job with its 1-minute, 5-minute,
  30-minute and 2-hour retries, `flags.published` per reached environment and
  `saved_group.updated` queued inside the writes' transactions, and Send test with the
  Deliveries table. The spec's own example proves the signature, and a local receiver
  checked every signature end to end on the dev server. As-built deltas: the flash is
  `ping`, the event id, not `ping_sent`; `revisions::reached` became the keys of
  `by_environment`; the timeout wording has no test, since the HTTP fake can't time
  out. 12 Rust tests in `tests/webhook_deliveries.rs`, 498 in all; Vitest 337. All
  seven gates pass. Tasks in [tasks.md](./cqr-262-deliver-webhooks/tasks.md).
- [CQR-263](https://linear.app/cqr/issue/CQR-263/group-the-sidebar-and-add-a-top-bar),
  folder [cqr-263-group-the-sidebar-and-add-a-top-bar/](./cqr-263-group-the-sidebar-and-add-a-top-bar/).
  Group the sidebar and add a top bar, step 1 of 9 for the redesign.
  **Status: implemented** on 2026-12-16, merged into `main` as PR #62 on 2026-12-17, branch `feat/group-sidebar-and-top-bar`,
  cut from `main`. No question round. Built per
  [plan.md](./cqr-263-group-the-sidebar-and-add-a-top-bar/plan.md): the sidebar's groups as
  data in `lib/navigation.ts`, the app's own frame in place of the kit's `SidebarLayout`,
  the account menu in the top bar, and crumbs from each page's layout function in place of
  `BackLink`. Neither planned risk happened: the production bundle keeps the arrow
  functions, and an SSR build rendered a page with its crumbs. As-built deltas: a phone
  shows the page and its parent only; `components/card.tsx` waits for CQR-264. 8 Vitest
  tests, 345 in all; 498 Rust tests. All seven gates pass. Tasks in
  [tasks.md](./cqr-263-group-the-sidebar-and-add-a-top-bar/tasks.md).
- [CQR-264](https://linear.app/cqr/issue/CQR-264/put-every-list-in-a-card),
  folder [cqr-264-put-every-list-in-a-card/](./cqr-264-put-every-list-in-a-card/).
  Put every list in a card, step 2 of 9 for the redesign.
  **Status: implemented** on 2026-12-16, merged into `main` as PR #63 on 2026-12-17, branch `feat/lists-in-cards`, cut from
  `feat/group-sidebar-and-top-bar`. No question round. Built per
  [plan.md](./cqr-264-put-every-list-in-a-card/plan.md): `Card` and `TableCard` on the kit's
  `bleed` table, `PageHeader` with a line per page, and the nine lists on both. No new
  tests, since nothing but markup changed; the browser check measured every table at 375.
  498 Rust tests, 345 Vitest. All seven gates pass. Tasks in
  [tasks.md](./cqr-264-put-every-list-in-a-card/tasks.md).
- [CQR-265](https://linear.app/cqr/issue/CQR-265/search-flags-and-list-the-ones-with-drafts),
  folder [cqr-265-search-flags-and-list-drafts/](./cqr-265-search-flags-and-list-drafts/).
  Search flags and list the ones with drafts, step 3 of 9 for the redesign.
  **Status: implemented** on 2026-12-16, merged into `main` as PR #64 on 2026-12-17, branch `feat/search-flags`, cut from
  `feat/lists-in-cards`. No question round. Built per
  [plan.md](./cqr-265-search-flags-and-list-drafts/plan.md): two filters and two counts in
  `flags::index`, the new columns, `LinkTabs`, and a paginator that keeps a list's filters.
  501 Rust tests, 354 Vitest. All seven gates pass. Tasks in
  [tasks.md](./cqr-265-search-flags-and-list-drafts/tasks.md).
- [CQR-266](https://linear.app/cqr/issue/CQR-266/give-the-flag-page-four-tabs),
  folder [cqr-266-give-the-flag-page-four-tabs/](./cqr-266-give-the-flag-page-four-tabs/).
  Give the flag page four tabs, step 4 of 9 for the redesign.
  **Status: implemented** on 2026-12-16, merged into `main` as PR #65 on 2026-12-17, branch `feat/flag-page-tabs`, cut from
  `feat/search-flags`. No question round. Built per
  [plan.md](./cqr-266-give-the-flag-page-four-tabs/plan.md) in three slices: the shared
  header, Review at `/draft`, and Test at `/evaluations/create`. 505 Rust tests, 367
  Vitest. All seven gates pass. Tasks in
  [tasks.md](./cqr-266-give-the-flag-page-four-tabs/tasks.md).
- [CQR-267](https://linear.app/cqr/issue/CQR-267/show-environments-and-rules-as-cards),
  folder
  [cqr-267-show-environments-and-rules-as-cards/](./cqr-267-show-environments-and-rules-as-cards/).
  Show environments and rules as cards, step 5 of 9 for the redesign.
  **Status: implemented** on 2026-12-16, merged into `main` as PR #66 on 2026-12-17, branch `feat/rules-as-cards`, cut from
  `feat/flag-page-tabs`. No question round. Built per
  [plan.md](./cqr-267-show-environments-and-rules-as-cards/plan.md) in three slices: the two
  cards, the rule cards, and the New and Edited marks. No backend change. 505 Rust tests,
  394 Vitest. All seven gates pass. Tasks in
  [tasks.md](./cqr-267-show-environments-and-rules-as-cards/tasks.md).
- [CQR-268](https://linear.app/cqr/issue/CQR-268/change-the-default-value-from-the-flag-page),
  folder
  [cqr-268-change-the-default-value-from-the-flag-page/](./cqr-268-change-the-default-value-from-the-flag-page/).
  Change the default value from the flag page, step 6 of 9 for the redesign.
  **Status: implemented** on 2026-12-16, merged into `main` as PR #67 on 2026-12-17, branch
  `feat/default-value-on-the-flag-page`, cut from `feat/rules-as-cards`. No question round.
  Built per [plan.md](./cqr-268-change-the-default-value-from-the-flag-page/plan.md) in two
  slices: the new route and control, then the details form without it. 507 Rust tests, 394
  Vitest. All seven gates pass. Tasks in
  [tasks.md](./cqr-268-change-the-default-value-from-the-flag-page/tasks.md).
- [CQR-269](https://linear.app/cqr/issue/CQR-269/add-and-edit-rules-in-a-dialog), folder
  [cqr-269-add-and-edit-rules-in-a-dialog/](./cqr-269-add-and-edit-rules-in-a-dialog/).
  Add and edit rules in a dialog, step 7 of 9 for the redesign. **Status: implemented** on 2026-12-16, merged into `main` as PR #68 on 2026-12-17, branch `feat/rule-dialog`, cut from
  `feat/default-value-on-the-flag-page`. No question round. Built per
  [plan.md](./cqr-269-add-and-edit-rules-in-a-dialog/plan.md) in two slices: every saved
  group on the flag page, then the dialog in place of the two pages. 502 Rust tests, 394
  Vitest. All seven gates pass. Tasks in
  [tasks.md](./cqr-269-add-and-edit-rules-in-a-dialog/tasks.md).
- [CQR-270](https://linear.app/cqr/issue/CQR-270/review-a-draft-in-two-columns), folder
  [cqr-270-review-a-draft-in-two-columns/](./cqr-270-review-a-draft-in-two-columns/).
  Review a draft in two columns, step 8 of 9 for the redesign. **Status: implemented** on 2026-12-16, merged into `main` as PR #69 on 2026-12-17, branch `feat/two-column-review`, cut from `feat/rule-dialog`. No
  question round. Built per
  [plan.md](./cqr-270-review-a-draft-in-two-columns/plan.md) in two slices: how the changes
  read, then the Publish panel and the activity. 505 Rust tests, 419 Vitest. All seven gates
  pass. Tasks in [tasks.md](./cqr-270-review-a-draft-in-two-columns/tasks.md).
- [CQR-271](https://linear.app/cqr/issue/CQR-271/lay-out-test-and-history), folder
  [cqr-271-lay-out-test-and-history/](./cqr-271-lay-out-test-and-history/).
  Lay out Test and History, step 9 of 9 for the redesign. **Status: implemented** on 2026-12-17, merged into `main` as PR #70 on 2026-12-17, branch `feat/test-and-history-layout`, cut from `feat/two-column-review`. No
  question round. Built per [plan.md](./cqr-271-lay-out-test-and-history/plan.md) in two slices, one per tab. No backend
  change. 505 Rust tests, 419 Vitest. All seven gates pass. Tasks in
  [tasks.md](./cqr-271-lay-out-test-and-history/tasks.md).
- No Linear issue yet, folder [dashboard/](./dashboard/). Build the dashboard, board E of the
  [dashboard plan](../features/admin-ui/dashboard.md), in seven steps over two stages.
  **Status: implemented** on 2026-12-17, merged into `main` as PR #71 on 2026-12-18, branch
  `feat/dashboard`, cut from `main` at `39a7d79`. No question round. Built per
  [plan.md](./dashboard/plan.md), a commit per step.
  Stage 1 added the environment cards, the flags table, the tiles, Who reads it and the
  admins' Webhooks card. Stage 2 added request counting in `reader_usage`, open streams in
  `open_streams`, and the traffic on the page. As-built deltas: the second tile reads
  "Requests, 24 hours", since it counts API key evaluations too; a reader's created date
  left the card; `open_streams` has no model; streams count for 30 seconds, as planned,
  after D6 first used a minute. 22 Rust tests in `tests/dashboard.rs`, 4 more in
  `tests/sdk_payloads.rs`, 2 in `tests/api_evaluations.rs` and 3 in `tests/sdk_streams.rs`,
  536 in all; 76 Vitest rows, 495 in all. All seven gates pass. Tasks in
  [tasks.md](./dashboard/tasks.md).
- No Linear issue for the tests, folder [stress-tests/](./stress-tests/). Test how the app behaves
  under stress: concurrency tests in `cargo test`, and load tests against a release build with
  fixed CPU and memory. **Status: implemented** on 2026-12-24, merged into `main` as PR #74 the
  same day, branch `feat/stress-tests`, cut from `main` at `388695e`. One round of three questions.
  20 concurrency tests, 7 of them ignored for the bugs in CQR-272, and seven load scenarios, five of
  which missed their limits at the Large load. No app behavior changed. Tasks and results in
  [tasks.md](./stress-tests/tasks.md).
- [CQR-273](https://linear.app/cqr/issue/CQR-273) and
  [CQR-276](https://linear.app/cqr/issue/CQR-276), folder
  [cqr-273-review-a-draft-under-its-lock/](./cqr-273-review-a-draft-under-its-lock/).
  Review a draft under its lock, so an editor's publish can't carry a production change made a
  moment before. **Status: implemented** on 2026-12-24, merged into `main` as PR #75 on 2026-12-25,
  branch `fix/review-a-draft-under-its-lock`, cut from `main`. No question round. The audit event
  and the webhooks now name such a change too. Two ignored tests pass and one is new. Tasks in
  [tasks.md](./cqr-273-review-a-draft-under-its-lock/tasks.md).
- [CQR-274](https://linear.app/cqr/issue/CQR-274), folder
  [cqr-274-lock-the-flag-before-a-discard/](./cqr-274-lock-the-flag-before-a-discard/).
  Lock the flag before a discard, so a discarded draft can't go live. **Status: implemented** on
  2026-12-24, merged into `main` as PR #76 on 2026-12-25, branch
  `fix/lock-the-flag-before-a-discard`, cut from `main`. No question round. It also stops an edit
  made during a discard from landing in the discarded draft. One ignored test passes and one is new.
  Tasks in [tasks.md](./cqr-274-lock-the-flag-before-a-discard/tasks.md).
- [CQR-275](https://linear.app/cqr/issue/CQR-275), folder
  [cqr-275-count-sign-in-attempts-first/](./cqr-275-count-sign-in-attempts-first/).
  Count a sign-in attempt before checking its password, so 50 guesses at once get five tries.
  **Status: implemented** on 2026-12-24, merged into `main` as PR #77 on 2026-12-25, branch
  `fix/count-sign-in-attempts-first`, cut from `main`. No question round. One ignored test passes.
  Tasks in [tasks.md](./cqr-275-count-sign-in-attempts-first/tasks.md).
- [CQR-277](https://linear.app/cqr/issue/CQR-277), folder
  [cqr-277-build-the-payload-once/](./cqr-277-build-the-payload-once/).
  Build the payload once for all the requests that wait for it after a publish. **Status:
  implemented** on 2026-12-24, merged into `main` as PR #78 on 2026-12-25, branch
  `fix/build-the-payload-once`, cut from `main`. No question round. One ignored test passes and two
  are new. CQR-283 replaces its code. Tasks in
  [tasks.md](./cqr-277-build-the-payload-once/tasks.md).
- [CQR-278](https://linear.app/cqr/issue/CQR-278), folder
  [cqr-278-one-pending-invitation-per-email/](./cqr-278-one-pending-invitation-per-email/).
  Allow one pending invitation per email when two admins invite it at once. **Status: implemented**
  on 2026-12-24, merged into `main` as PR #79 on 2026-12-25, branch
  `fix/one-pending-invitation-per-email`, cut from `main`. No question round. One ignored test
  passes. Tasks in [tasks.md](./cqr-278-one-pending-invitation-per-email/tasks.md).
- [CQR-279](https://linear.app/cqr/issue/CQR-279), folder
  [cqr-279-a-taken-key-is-a-field-error/](./cqr-279-a-taken-key-is-a-field-error/).
  Show the key error when two people create the same key at once, on all five forms with a key.
  **Status: implemented** on 2026-12-24, merged into `main` as PR #80 on 2026-12-25, branch
  `fix/a-taken-key-is-a-field-error`, cut from `main`. No question round. One ignored test passes
  and one is new. Tasks in [tasks.md](./cqr-279-a-taken-key-is-a-field-error/tasks.md).
- [CQR-282](https://linear.app/cqr/issue/CQR-282), folder
  [cqr-282-deliver-ten-webhooks-at-a-time/](./cqr-282-deliver-ten-webhooks-at-a-time/).
  Deliver ten webhooks at a time, so one receiver that hangs doesn't hold up the others. **Status:
  implemented** on 2026-12-24, merged into `main` as PR #81 on 2026-12-25, branch
  `fix/deliver-ten-webhooks-at-a-time`, cut from `main`. No question round. The `slow-webhook` load
  test passes. Tasks in [tasks.md](./cqr-282-deliver-ten-webhooks-at-a-time/tasks.md).
- [CQR-283](https://linear.app/cqr/issue/CQR-283), folder
  [cqr-283-stop-using-postgresql-as-the-cache/](./cqr-283-stop-using-postgresql-as-the-cache/).
  Keep the cache in Redis and the finished payload in each process's memory. **Status: implemented**
  on 2026-12-24, merged into `main` as PR #82 on 2026-12-25, branch
  `fix/keep-the-payload-in-memory`, cut from `fix/build-the-payload-once`. No question round. With
  1,000 flags one app holds 6,400 to 8,000 payload reads a second instead of 300. As-built deltas:
  the payload stays out of Redis, and a tick makes up for a change made while Redis is down. 11
  tests are new. Tasks in [tasks.md](./cqr-283-stop-using-postgresql-as-the-cache/tasks.md).
- [CQR-280](https://linear.app/cqr/issue/CQR-280), folder
  [cqr-280-keep-evaluations-from-killing-the-app/](./cqr-280-keep-evaluations-from-killing-the-app/).
  Evaluate from the payload in memory, and refuse what goes past 100 evaluations at once. **Status:
  implemented** on 2026-12-24, merged into `main` as PR #84 on 2026-12-25, branch
  `fix/keep-evaluations-from-killing-the-app`, cut from `fix/keep-the-payload-in-memory`. No
  question round. With 1,000 flags one app holds 2,400 to 2,880 evaluations a second instead of 130,
  and a peak no longer kills it. Two tests are new. Tasks in
  [tasks.md](./cqr-280-keep-evaluations-from-killing-the-app/tasks.md).
- [CQR-281](https://linear.app/cqr/issue/CQR-281), folder
  [cqr-281-tell-every-stream-in-time/](./cqr-281-tell-every-stream-in-time/).
  Tell every open stream about a publish within 5 seconds. CQR-283 had already done it, so this
  cycle measures it, guards it with a test, and updates the docs for the whole set. **Status:
  implemented** and merged into `main` as PR #85 on 2026-12-25, branch
  `fix/tell-every-stream-in-time`, cut from `fix/keep-evaluations-from-killing-the-app`. No question
  round. Tasks in [tasks.md](./cqr-281-tell-every-stream-in-time/tasks.md).
- [CQR-284](https://linear.app/cqr/issue/CQR-284) and
  [CQR-285](https://linear.app/cqr/issue/CQR-285), folder
  [cqr-284-compress-the-payload-and-serve-it-from-memory/](./cqr-284-compress-the-payload-and-serve-it-from-memory/).
  Compress the SDK payload, and answer reads from the server's memory instead of asking PostgreSQL and
  Redis each time. **Status: implemented** and merged into `main` as PR #87 on 2026-12-25, branch
  `feat/compress-the-payload-and-serve-it-from-memory`, cut from `main` at `b0776d2`. One round of two
  questions. With 1,000 flags the payload is 43 KB instead of 597 KB, one app holds 12,800 reads a
  second, and no read fails while PostgreSQL or Redis is stopped. A change now takes up to about a
  second to reach apps. Saved groups on their own URL became CQR-286. 23 tests are new. Tasks and
  results in [tasks.md](./cqr-284-compress-the-payload-and-serve-it-from-memory/tasks.md).
- [CQR-286](https://linear.app/cqr/issue/CQR-286), folder
  [cqr-286-leave-out-saved-groups-an-app-already-has/](./cqr-286-leave-out-saved-groups-an-app-already-has/).
  Leave saved groups out of the payload for an app that already has them. **Status: in review** as
  PR #88 since 2026-12-26, branch `feat/leave-out-saved-groups-an-app-already-has`, cut from `main` at `bb97680`. One round,
  before the cycle: one request, not a URL for the groups. With 10,000 UUIDs in a group, an app
  downloads 15 KB after a change to a flag instead of 225 KB. SDK 0.4.0 does this, and older ones get
  everything as before. Ten tests are new. Tasks and results in
  [tasks.md](./cqr-286-leave-out-saved-groups-an-app-already-has/tasks.md).
