# Tasks: Fill Test attributes from the schema

CQR-258. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/fill-test-attributes-from-schema`, cut from
`feat/build-rules-from-attributes`. One commit per task, with its checkbox update in
the same commit.

- [x] **1. Build test attributes from typed fields**
  - Write the `attributesFromFields` and `fieldsFromAttributes` Vitest rows and see
    them fail.
  - Add `resources/js/lib/test-attributes.ts`, per approach 1.
  - Done when: `npm test`, `npm run types:check` and `npm run check` pass.
  - Commit: `feat(CQR-258): build test attributes from typed fields`.
  - Result, 2026-12-11: CQR-258 moved to In Progress. The 30 rows failed first, with
    no module to import, then passed: 15 for `attributesFromFields`, each type with
    empty, blank and unreadable fields left out and the schema's order kept, and 15
    for `fieldsFromAttributes`, each type with undeclared keys, an enum value outside
    its list, an object and `null` left over, and a round trip. Built as planned.
    `npm run types:check` and `npm run check` are clean; Vitest in `resources/` passes
    191.

- [x] **2. Fill Test attributes from the schema**
  - Write the typed evaluation test in `tests/evaluations.rs`, per approach 3.
  - Add `components/test-attributes-input.tsx` and use it in `TestAttributes`, per
    approach 2.
  - Check in the built-in browser at 375 px and 1280 px, light and dark: each type's
    field, an evaluation from the fields, empty fields left out, Edit as JSON with an
    extra key, switching back and the line naming it, bad JSON, the server's error,
    and the textarea with every attribute archived.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-258): fill test attributes from the schema`.
  - Result, 2026-12-11: the typed evaluation test passed at once, as planned, since
    evaluation reads every value as text; it guards that. Built per approach 2; the
    kept-state risk didn't happen, as `preserveState` keeps the fields and the JSON
    text through the redirect. As-built deltas, both found in the browser check:
    switching tabs clears the server's error through the form's `clearErrors`, since
    it belongs to the other input; and a key the fields now send isn't named as left
    in the JSON, since the field's value wins when the JSON opens. Browser check as the
    seeded editor on `checkout-redesign`: two columns of fields with their types and
    descriptions; `u_3`, `BR`, `pro` and 30 sent `{"age":30,"country":"BR","id":"u_3","plan":"pro"}`,
    the empty email left out, and development answered Rule 1; Edit as JSON filled
    the textarea from them; JSON with `u_9`, `"gold"` for `plan`, `plan_tier` and
    `"41"` for `age` evaluated to the default and, switching back, filled `id` and
    `age` and said "Left in the JSON: plan, plan_tier"; picking a plan dropped `plan`
    from that line and won in the JSON; `[1]` drew the server's error, which switching
    cleared, and kept the fields with "That isn't a JSON object, so the fields kept
    their values."; with all five archived the v1 textarea and wording came back and
    evaluated `u_4`. All five were unarchived after. Checked at 1280 px light and
    375 px dark, one column and no overflow at 375 px, no console errors. Not
    browser-checked: the server's error on the Fields tab, which needs 10,000
    characters of fields. Gates: `cargo test` 454 (1 new), `clippy`, `fmt`,
    `types:check`, `check` clean, `npm test` 713 (317 in the repo, 30 new), build ok.

- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `features/admin-ui/README.md` and `.cycles/README.md`.
  - Commit: `docs(CQR-258): record the as-built test attributes form`.
  - Result, 2026-12-11: `architecture.md` has the CQR-258 block after CQR-257's and
    the test rows at 454 and 317; `product.md` and `roadmap.md` (CQR-258 implemented,
    feature 10 in review) describe the typed fields; `.specs/README.md` has feature 10
    in review and the build status on `feat/fill-test-attributes-from-schema`;
    `features/admin-ui/README.md` has their entry and ticket row; `.cycles/README.md`
    has this cycle's entry. Feature 9's merge was already recorded in CQR-255's
    as-built. The PR lands in task 4.

- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/build-rules-from-attributes`.
  - Move CQR-258 to In Review and link the PR.
  - Commit: `docs(CQR-258): hand off the cycle`.
  - Result, 2026-12-11: pushed `feat/fill-test-attributes-from-schema` and opened
    [PR #57](https://github.com/qreidt/rs-feature-flags/pull/57) against
    `feat/build-rules-from-attributes`, stacked on #56. CQR-258 is In Review with the
    PR linked. `roadmap.md` and `.cycles/README.md` name the PR.
