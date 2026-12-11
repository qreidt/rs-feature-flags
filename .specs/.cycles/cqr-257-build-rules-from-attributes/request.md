# Request: Build rules from the attribute schema

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-257](https://linear.app/cqr/issue/CQR-257/build-rules-from-the-attribute-schema), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 3 of 4 for feature 10, Attribute schema. Created 2026-12-07. |
| **Branch**       | `feat/build-rules-from-attributes`, cut from `feat/manage-attributes` at `6ccaf24`. The PR targets that branch (PR #55).                        |
| **User framing** | "Start implementing each one of issues for this item. For each of them: create a cycle with plan.md and tasks.md, start implementing each task inside the cycle, commit after finishing each of them, create a PR pointing to the branch from the issue before it. If it's the first issue, just point to main." |
| **Type**         | Feature. Server checks on rules and groups, the typed condition editor, and a note on the flag page.                                            |
| **Size**         | Large. The ticket estimates 6 hours.                                                                                                             |
| **Blocked by**   | [CQR-256](https://linear.app/cqr/issue/CQR-256), in review as PR #55, and feature 9's CQR-253, merged.                                          |
| **Blocks**       | [CQR-258](https://linear.app/cqr/issue/CQR-258).                                                                                                 |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/6y4dtg3gRzSoFdmPam8ogj |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

The rule form offers the declared attributes, and only the operators and values that
fit each one's type.

## Decisions (from the ticket)

1. With no attributes declared, the form keeps v1's free-text attribute field, so a
   fresh install still works.
2. With some declared, the attribute field is a select of unarchived attributes, each
   shown with its type.
3. Operators by type:

   | Type    | Operators                                                 | Value field                          |
   |---------|-----------------------------------------------------------|--------------------------------------|
   | string  | equals, not equals, in, not in, contains                  | text, or a list for in and not in    |
   | number  | equals, not equals, in, not in, and the four comparisons  | number                               |
   | boolean | equals, not equals                                        | a true or false select               |
   | enum    | equals, not equals, in, not in                            | the enum's values to pick from       |

   The ID group operators are offered on identifier attributes only. The condition
   group operators don't use an attribute.
4. The server checks the same rules whenever the schema isn't empty: an undeclared or
   archived attribute, an operator that doesn't fit its type, or an enum value outside
   its list is a field error.
5. The rollout's hash attribute becomes a select of identifier attributes.
6. The saved group form follows suit: an ID list picks an identifier attribute, and a
   condition group uses the typed editor.
7. Existing rules aren't changed. The flag page marks a condition whose attribute is
   undeclared or archived: "`plan_tier` isn't in the attribute schema."
8. The operator table lives in one place each side: a function on `Attribute` in Rust,
   and one in `resources/js/lib/` with a Vitest table.

Files from the ticket: `src/models/attribute.rs` and `src/models/targeting_rule.rs`,
`src/http/handlers/flags/environments/rules.rs` and `src/http/handlers/saved_groups.rs`,
`resources/js/pages/Flags/Rules/*.tsx`, `resources/js/pages/SavedGroups/*.tsx` and
`resources/js/pages/Flags/Show.tsx`, the shared condition editor in
`resources/js/components/`, `resources/js/lib/attribute-operators.ts` and its test, and
`tests/targeting_rules.rs` and `tests/saved_groups.rs`.

From the design page: the attribute select reads "plan · enum"; an enum's `in` and
`not_in` pick from its values; the error for a misfit operator reads like "contains"
doesn't fit a number.

## Acceptance criteria

- [ ] With an empty schema, the rule form works as in v1
- [ ] With a schema, the form offers only declared, unarchived attributes and the
      operators and values their types allow
- [ ] The server rejects an undeclared or archived attribute, an operator that doesn't
      fit, and an enum value outside the list
- [ ] The hash attribute select lists identifier attributes only
- [ ] The flag page flags conditions on undeclared or archived attributes
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark
- [ ] All seven gates pass
