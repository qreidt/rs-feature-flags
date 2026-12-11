# Tasks: Build rules from the attribute schema

CQR-257. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/build-rules-from-attributes`, cut from `feat/manage-attributes`. One
commit per task, with its checkbox update in the same commit.

- [x] **1. Give each type its operators**
  - Write the `allows` and `value_error` test in `tests/attributes.rs` and see it fail.
  - Add `DataType::operators` and `words`, `Attribute::schema`, `allows` and
    `value_error`, per approach 1.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-257): give each attribute type its operators`.
  - Result, 2026-12-11: CQR-257 moved to In Progress. The test failed first, to
    compile, then passed: each type's operators plus the condition group pair, the ID
    pair on an identifier only, each type's value check, and the schema leaving out an
    archived attribute. Built as planned. `cargo test` passes 443; `clippy` and
    `fmt --check` are clean.

- [x] **2. Check rules and groups against the schema**
  - Write the tests of approach 6 in `tests/targeting_rules.rs`, `tests/saved_groups.rs`
    and `tests/flags.rs`, and see them fail.
  - Add `InSchema`, `OperatorFits`, `ValuesFit` and `IsIdentifier`, the dotted regexes
    and the `attributes` props, per approaches 2 and 3.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-257): check rules and groups against the schema`.
  - Result, 2026-12-11: the six rule tests, the three group tests and the flag page
    test failed first, then passed, and the two regex message tests took the new
    wording. Built as planned. None of the three risks happened: `OperatorFits` runs
    on the enum-typed `operator`, the schema loads per rule with no visible cost, and
    no seeded test posts a rule outside the seeded schema. As-built delta: a shared
    `declared_beside` reads the attribute beside a field for `OperatorFits` and
    `ValuesFit`. `cargo test` passes 453, 10 new; `clippy` and `fmt --check` are clean.

- [x] **3. Build the typed forms and the flag page note**
  - Write the `operatorsFor` and `strayAttributes` Vitest rows and see them fail.
  - Add the operator table, the typed condition editor, the hash and group attribute
    selects, the pages' props and the flag page note, per approaches 4 and 5.
  - Check in the built-in browser at 375 px and 1280 px, light and dark: a rule on each
    type, an enum's checkboxes, a misfit the server catches, the hash select, an ID
    group's attribute, a condition group, the note on a stray rule, and the free-text
    form with every attribute archived.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-257): build rules from the attribute schema`.
  - Result, 2026-12-11: the six `operatorsFor` rows and nine `strayAttributes` rows
    failed first, then passed. Built as planned. As-built deltas: the identifier select
    is its own component, `components/identifier-field.tsx`, shared by the rule and
    group forms; a saved value outside an enum or boolean select stays as "gold · not
    a value". Browser check as the seeded editor: a rule on `plan` (its four operators,
    its description, a checkbox per value) and `age` (number operators without
    `contains`, a decimal input) with a 25% rollout whose select lists only `id`,
    saved to the draft; archiving `age` put "`age` isn't in the attribute schema."
    under the rule, and saving its edit form drew the server's error on the
    attribute; the group form's ID attribute lists only `id`, and a condition group's
    rows offer no group operators; with all five archived the rule form went back to
    free text and the note went away. All five were unarchived and the test draft
    discarded after. Checked at 1280 px light and 375 px dark, with no overflow.
    Gates: `cargo test` 453, `clippy`, `fmt`, `types:check`, `check` clean, `npm test`
    683 (287 in the repo, 15 new), build ok.

- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `features/admin-ui/README.md` and `.cycles/README.md`.
  - Commit: `docs(CQR-257): record the as-built typed rule form`.
  - Result, 2026-12-11: `architecture.md` has the CQR-257 block after CQR-256's and
    the test rows at 453 and 287; `product.md`, `roadmap.md` (CQR-257 implemented)
    and `.specs/README.md` (build status on `feat/build-rules-from-attributes`)
    describe the typed forms; `features/admin-ui/README.md` has their entry and
    ticket row; `.cycles/README.md` has this cycle's entry. The PR lands in task 5.

- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/manage-attributes`.
  - Move CQR-257 to In Review and link the PR.
  - Commit: `docs(CQR-257): hand off the cycle`.
  - Result, 2026-12-11: pushed `feat/build-rules-from-attributes` and opened
    [PR #56](https://github.com/qreidt/rs-feature-flags/pull/56) against
    `feat/manage-attributes`, stacked on #55. CQR-257 is In Review with the PR linked.
    `roadmap.md` and `.cycles/README.md` name the PR.
