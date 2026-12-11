# Tasks: Use saved groups in the rule form and on the flag page

CQR-253. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/use-saved-groups-in-rules`, cut from `feat/evaluate-saved-groups`. One
commit per task, with its checkbox update in the same commit.

- [x] **1. Check the group a rule names**
  - Move CQR-253 to In Progress in Linear when this task starts.
  - Write the `tests/targeting_rules.rs` tests of the plan and see them fail.
  - Add `group_kind` and `reads_attribute`, the two implicit rules, the group lookup in
    `FitsOperator`, `GroupSummary::all` and `named_in`, and the three pages' props, per
    approach 1.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-253): check the group a rule names`.
  - Result: `Operator::group_kind` and `reads_attribute`, and `Condition::group_key`,
    which `flag_definitions::saved_groups` now reads too. `AttributeRequired` and
    `HasValues` replace `required` on a condition's attribute and values; `FitsOperator`
    looks up the group. `GroupSummary::all` feeds both rule forms and the groups list;
    `GroupSummary::named_in` feeds the flag page. The CQR-252 nesting test now gives each
    operator a group of its kind, since the kind check comes first. fmt clean, clippy 0,
    cargo test 421 passed (5 new).

- [x] **2. Pick a group in the rule form**
  - The TypeScript operators and helpers, and `ConditionEditor`'s group select, per
    approach 2. The saved group form passes no groups.
  - Done when: `npm run types:check`, `npm run check` and `npm test` pass.
  - Commit: `feat(CQR-253): pick a group in the rule form`.
  - Result: the four operators in TypeScript, `groupKindOf` and `readsAttribute`.
    `ConditionEditor` offers them under a "Saved groups" option group only when given
    `groups`, which `TargetingRuleForm` passes from both pages' `saved_groups`; the
    group select spans two columns when the attribute is hidden. A 5-row
    `groupKindOf` table, 222 Vitest rows in the repo. types:check, check and npm test
    pass. The browser check waits for task 3, with the sentences.

- [x] **3. Read group rules on the flag page**
  - Add the `describeCondition` rows and see them fail, then approach 3.
  - Check it in the built-in browser as the seeded editor: add an `in_group` and a
    `matches_group` rule, edit one, read the sentences and follow a link, Test
    attributes on the draft, then discard the draft. 375 and 1280 px, light and dark.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-253): read group rules on the flag page`.
  - Result: `describeCondition(condition, groups)` names a group with a link and an ID
    group's size, or reads an unknown key as code; `SentencePart.href` renders as a
    `TextLink`. `RuleSentence` takes `groups`, which `Flags/Show` passes down through
    `Environments`. 8 `describeCondition` rows, 230 Vitest rows in the repo. Browser, as
    the seeded editor on the running server: an empty group select refused with "Choose
    a group."; Beta testers filled the attribute with `id`; matches group hid the
    attribute; the draft read "If `id` is in group Beta testers (5 IDs) and the user
    matches group Internal staff, serve `true`"; Test attributes on the draft gave Rule 1
    for `u_3` and the default for `u_9`; the edit form restored both groups and the
    `not_` operators kept them; the link opened Beta testers, whose Used by listed the
    draft; the group form offered no group operator. 375 and 1280 px, light and dark.
    Draft revision 8 discarded afterwards. All seven gates pass: cargo test 421, npm test
    230 in the repo.

- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-253): record the as-built group rules`.
  - Result: `architecture.md` gains an Implemented (CQR-253) block under saved groups,
    and the gate rows read 421 and 230. `product.md` item 9, `roadmap.md`'s paragraph
    and row (PR #52), `.specs/README.md`'s under-way bullet and build status, the
    `.cycles/README.md` entry, and an admin UI decision with its ticket row follow.

- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/evaluate-saved-groups`, stacked on #51.
  - Move CQR-253 to In Review and link the PR.
  - Commit: `docs(CQR-253): hand off the cycle`.
  - Result: PR [#52](https://github.com/qreidt/rs-feature-flags/pull/52) against
    `feat/evaluate-saved-groups`, stacked on #51. CQR-253 is In Review with the PR
    linked. No checks had reported when it opened.
