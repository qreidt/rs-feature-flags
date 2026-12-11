# Request: Fill Test attributes from the schema

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-258](https://linear.app/cqr/issue/CQR-258/fill-test-attributes-from-the-schema), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 4 of 4 for feature 10, Attribute schema. Created 2026-12-07. |
| **Branch**       | `feat/fill-test-attributes-from-schema`, cut from `feat/build-rules-from-attributes` at `4bfa6e1`. The PR targets that branch (PR #56).          |
| **User framing** | "Start implementing each one of issues for this item. For each of them: create a cycle with plan.md and tasks.md, start implementing each task inside the cycle, commit after finishing each of them, create a PR pointing to the branch from the issue before it. If it's the first issue, just point to main." |
| **Type**         | Feature. A typed form for Test attributes on the flag page. No server change.                                                                    |
| **Size**         | Small. The ticket estimates 3 hours.                                                                                                             |
| **Blocked by**   | [CQR-257](https://linear.app/cqr/issue/CQR-257), in review as PR #56.                                                                            |
| **Blocks**       | Nothing. It ends feature 10.                                                                                                                     |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page, whose working mock shows the switch between fields and JSON: https://claude.ai/artifact/6y4dtg3gRzSoFdmPam8ogj |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

Testing a flag means filling in typed fields, not writing JSON by hand.

## Decisions (from the ticket)

1. With attributes declared, the flag page's Test attributes shows one field per
   unarchived attribute: text, a number, a true or false select, or the enum's values.
   Empty fields are left out of the attributes.
2. "Edit as JSON" switches to v1's textarea, filled from the fields, for attributes
   outside the schema. Switching back keeps the declared ones and says which keys it
   left in the JSON.
3. With no attributes declared, the textarea stays as in v1.
4. Nothing changes on the server: the form still sends `attributes` as a JSON object.
5. `attributesFromFields` builds the object, with a Vitest table covering each type and
   empty fields.

Files from the ticket: `resources/js/pages/Flags/Show.tsx`,
`resources/js/lib/test-attributes.ts` and its test, `src/http/handlers/flags.rs`
(passes the schema to the page) and `tests/flags.rs`.

From the design page's mock: the fields sit two to a row, each labelled with its key
and type; switching to JSON writes the fields' object plus the keys left over;
switching back fills the declared keys, keeps the rest aside and says "Left in the
JSON: plan_tier", and JSON that doesn't parse leaves the fields as they were.

## Acceptance criteria

- [ ] With a schema, Test attributes shows a typed field per attribute and evaluates
      what they hold
- [ ] Empty fields aren't sent
- [ ] "Edit as JSON" carries the fields over and accepts other keys
- [ ] With no schema, the JSON textarea works as before
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark
- [ ] All seven gates pass
