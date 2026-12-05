# Tasks: Show each environment's rules on the flag page

CQR-215. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/show-each-environments-rules-on-the-flag-page`, cut from
`feat/evaluate-a-flag-for-a-users-attributes`. One commit per task, with its checkbox
update in the same commit.

- [x] **1. Load the rules on the flag page and seed one**
  - Move CQR-215 to In Progress in Linear when this task starts.
  - Write the four tests of approach 6 and see the page-props and seeder ones fail.
  - Change `flags::show` per approach 1 and the seeder per approach 5.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-215): load each environment's rules on the flag page`.
  - Result, 2026-12-05: CQR-215 moved to In Progress. The page-props and seeder tests
    failed first, 3 of 4: the seeder-alone test passes before and after, as a guard.
    `query(..).with(..)` works inside `load`, so the first risk didn't happen.
    `cargo test` passes 98. `clippy` and `fmt --check` are clean.

- [x] **2. Draw the rule blocks**
  - Add the types per approach 2.
  - Add `describeCondition` and its 9-row test per approach 3.
  - Draw the blocks in `Flags/Show.tsx` per approach 4.
  - Done when: `npm run types:check`, `npm run check`, `npm test` and `npm run build`
    pass.
  - Commit: `feat(CQR-215): show each environment's rules on the flag page`.
  - Result, 2026-12-05: the types, `describeCondition` with `operatorWords`, and the
    blocks in `Flags/Show.tsx`, built as planned. `EnvironmentSwitches` became
    `Environments` with one `EnvironmentRules` item per environment, and the page no
    longer needs `enabledEnvironmentIds`, which the list still uses. The intro line now
    also says rules run in order. `npm test` passes 38 in the repo (29 plus 9 rows).
    `types:check`, `check` and `build` pass.

- [x] **3. Check it in the browser**
  - `laravel migrate:fresh --seed`, sign in as `test@example.com`, open
    `/flags/checkout-redesign`.
  - See the development rule, the "Everyone else gets" line, the empty staging and
    production blocks, and an off environment's dimmed rules after turning
    development off. Light and dark.
  - Commit: `docs(CQR-215): record the browser check`.
  - Result, 2026-12-05: after `laravel migrate:fresh --seed`, signed in as
    `test@example.com` on the dev server at `localhost:8000`. `development` showed
    "1. If `country` is one of `BR`, `PT`, serve `true`" with the seeded description
    under it, then "Everyone else gets `false`". `staging` and `production` showed the
    off line and "No rules. Everyone gets the default value." Turning `development` off
    kept its rule, dimmed, under the off line, and turning it back on restored it.
    Checked in dark and light. No console errors from the page. A second `npm run dev`
    found the ports taken by one already running, so the check used that one.

- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-215): record the as-built rule blocks`.
  - Result, 2026-12-05: `architecture.md` gains a CQR-215 block under Frontend
    structure and the 98 and 38 test counts. `features/admin-ui/README.md` describes the
    rule blocks and lists the ticket. `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md` record the cycle.

- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/evaluate-a-flag-for-a-users-attributes`.
  - Move CQR-215 to In Review and link the PR.
  - Commit: `docs(CQR-215): hand off the cycle`.
  - Result, 2026-12-05: pushed and opened
    [PR #13](https://github.com/qreidt/rs-feature-flags/pull/13) against the CQR-214
    branch. CQR-215 is In Review with the PR linked. CQR-216 cuts its branch from this
    one.
