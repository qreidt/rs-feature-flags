# Tasks: Edit and delete a targeting rule

CQR-217. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/edit-and-delete-a-targeting-rule`, cut from `feat/add-a-targeting-rule`.
One commit per task, with its checkbox update in the same commit.

- [x] **1. Update and delete a rule it owns**
  - Move CQR-217 to In Progress in Linear when this task starts.
  - Write the tests of approach 6 and see them fail.
  - Add the routes, `rules::{edit, update, destroy}` and `ensure_rule_of` per
    approaches 1 to 3. `edit` renders a page that task 2 writes.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-217): update and delete a targeting rule`.
  - Result, 2026-12-05: CQR-217 moved to In Progress. 7 tests, run before the `src`
    changes: 6 failed, and the 404 one passed through the fallback route. Built per
    approaches 1 to 3. `served_value` holds the parsing `store` and `update` share. A
    heading-only `Flags/Rules/Edit.tsx` lets the page test pass before task 2. Neither
    risk happened: `abort_unless` returns `laravel::Result<()>`, and `update!` takes the
    `Json` as `create!` does. With the check replaced by `Ok(())`, the 404 test fails,
    so it tests the check. `cargo test` passes 118. `clippy` and `fmt --check` are
    clean.

- [x] **2. Build the edit page**
  - `pages/Flags/Rules/Edit.tsx` with the delete dialog per approach 4, and the "Edit"
    links on `Flags/Show` per approach 5.
  - Done when: `npm run types:check`, `npm run check`, `npm test` and `npm run build`
    pass.
  - Commit: `feat(CQR-217): edit and delete a rule from its page`.
  - Result, 2026-12-05: built per approaches 4 and 5. `DeleteRule` follows
    `DeleteFlag`. The line under the heading says saving keeps the rule's place. On
    the flag page, each rule's text takes the free width and a plain "Edit" sits at the
    end of its line. No new frontend tests: `TargetingRuleForm` already turns a rule
    into rows with the tested `valuesText`. `npm test` passes 49 in the repo.
    `types:check`, `check` and `build` pass.

- [x] **3. Check it in the browser**
  - On the seeded database, signed in as `test@example.com`: open a rule from the flag
    page, see its rows, description and serve value filled in, change an operator and a
    value and save, see an error on a bad submit, cancel and confirm the delete dialog,
    and check the other rules keep their order. Light and dark.
  - Commit: `docs(CQR-217): record the browser check`.
  - Result, 2026-12-05, in the built-in browser against `npm run dev`, after signing in
    again, since the `src` changes restarted the server:
    - Two rules added to `checkout-redesign` in `development`, after the seeded one:
      `plan` is `pro`, and a catch-all serving `false`. Each line ends with an "Edit"
      link, dimmed with the rules in the off `staging` block.
    - Rule 1's form came back filled in: the description, the `in` textarea with `BR`
      and `PT`, and Serve on.
    - An added `age` "is at least" `abc` row showed "Enter a number." under it and kept
      every row. With `18`, and `AO` added to the list, it saved as "If `country` is
      one of `BR`, `PT`, `AO` and `age` is at least `18`, serve `true`", still first.
    - In dark mode, rule 2's Delete opened "Delete this rule?". Cancel closed it and
      kept the rule. Confirming deleted it and returned to the flag page, with the
      edited rule first and the catch-all second.
    - `/flags/welcome-message/environments/development/rules/1/edit`, a
      `checkout-redesign` rule under another flag, is a 404.
    - The console had only refused connections from loads during the server restart.

- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-217): record the as-built rule editing`.
  - Result, 2026-12-05: `architecture.md` has a CQR-217 block under Frontend
    structure, with the routes, why the parameter is `{targeting_rule}`, the ownership
    check and why `scope_bindings` can't do it, and the edit page. The gates table
    reads 118. `product.md` adds editing to feature 3. `roadmap.md` marks CQR-217
    implemented. `README.md` adds it to the status and moves the build status to this
    branch. `.cycles/README.md` gains the entry, and `features/admin-ui/README.md` a
    design decision and the ticket row.

- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/add-a-targeting-rule`.
  - Move CQR-217 to In Review and link the PR.
  - Commit: `docs(CQR-217): hand off the cycle`.
  - Result, 2026-12-05: PR #15,
    https://github.com/qreidt/rs-feature-flags/pull/15, against
    `feat/add-a-targeting-rule`, stacked on #14. CQR-217 is In Review with the PR
    linked. `roadmap.md` and `.cycles/README.md` record the PR.
