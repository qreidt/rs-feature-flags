# Tasks: List, create, edit and delete saved groups at /saved-groups

CQR-251. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/manage-saved-groups`, cut from `feat/add-the-saved-groups-table`. One
commit per task, with its checkbox update in the same commit.

- [x] **1. Serve the group routes**
  - Move CQR-251 to In Progress in Linear when this task starts.
  - Write the `tests/saved_groups.rs`, `tests/roles.rs` and `tests/audit_log.rs` tests
    of the plan and see them fail.
  - Add the inputs, `members`, `SavedGroup::uses`, the handler, its routes, the shared
    ability, the audit subject and its link, per approaches 1 to 3, with first
    `SavedGroups/*` pages.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-251): serve the saved group routes`.
  - Result: six routes, `SavedGroup::uses` over live and draft rules through
    `json_contains`, `audit::Changes::insert` for the ID counts, and placeholder pages.
    The tests write group conditions into `targeting_rules` as JSON. fmt clean, clippy 0,
    cargo test 408 passed (14 new: 11 HTTP tests, 2 unit tests in the handler, 1 audit log
    link).

- [x] **2. Share the condition editor**
  - Move the condition rows out of `TargetingRuleForm` into
    `components/condition-editor.tsx`, per approach 4.
  - Check in the built-in browser that adding and editing a rule still works.
  - Done when: the npm gates pass.
  - Commit: `feat(CQR-251): share the condition editor`.
  - Result: `ConditionEditor` and `useConditionRows` in `components/condition-editor.tsx`;
    the rule form keeps only the empty text. In the built-in browser as the seeded editor,
    a two-condition rule added to `checkout-redesign` read "If country is BR and plan is
    one of pro, team, serve true", its edit page loaded both rows, and removing one saved;
    the test draft was then discarded. types:check, check, npm test (202 in the repo) and
    build pass.

- [x] **3. Build the group pages**
  - Write `saved-groups.test.ts` and the `audit-events.test.ts` rows and see them fail.
  - Add `lib/saved-groups.ts`, the three pages, the sidebar item and the audit log
    words, per approach 4.
  - Check in the built-in browser as the seeded viewer and editor at 375 px and
    1280 px, light and dark: the list, creating each kind with pasted repeats and the
    limit, editing, Used by, the refused and the allowed delete, and the log.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-251): manage saved groups`.
  - Result: `components/saved-group-form.tsx` holds both forms; `ConditionEditor` gained
    `readOnly`. In the built-in browser: an ID group pasted as six entries counted and
    saved 4 IDs on `account_id`; 10,001 IDs turned the count red and the server answered
    "Enter at most 10,000 IDs. This list has 10,001."; a condition group with no
    conditions was refused, then saved, then edited to 2 conditions; the log read "Ana
    Souza edited saved group `pro-in-brazil`" with links to the group; the allowed delete
    removed both test groups; the viewer saw no Create group, and both edit pages
    disabled with no buttons. Used by, the dialog listing uses and the refused alert were
    checked with sample props, since no rule can name a group before CQR-253; their
    server side is in the feature tests. Checked at 1280 px and 375 px, light and dark.
    Found on the way: the editor's list error used `ErrorMessage` outside a `Field`,
    which Headless UI throws on, blanking the page; it's now a plain alert. All seven
    gates pass: npm test 217 in the repo (15 new), cargo test 408.

- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-251): record the as-built saved group pages`.
  - Result: an "Implemented (CQR-251)" block under Data, both gate rows at 408 and 217,
    `manage_saved_groups` with the other abilities, the product and roadmap lines, the
    ticket table's PR #50, the build status, the cycle index entry, and the admin UI's
    "Saved groups read like projects" decision and ticket row.

- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/add-the-saved-groups-table`, stacked on
    #49.
  - Move CQR-251 to In Review and link the PR.
  - Commit: `docs(CQR-251): hand off the cycle`.
  - Result: [PR #50](https://github.com/qreidt/rs-feature-flags/pull/50), against
    `feat/add-the-saved-groups-table`. CQR-251 is In Review in Linear with the PR linked.
