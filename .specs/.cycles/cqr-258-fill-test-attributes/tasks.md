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

- [ ] **2. Fill Test attributes from the schema**
  - Write the typed evaluation test in `tests/evaluations.rs`, per approach 3.
  - Add `components/test-attributes-input.tsx` and use it in `TestAttributes`, per
    approach 2.
  - Check in the built-in browser at 375 px and 1280 px, light and dark: each type's
    field, an evaluation from the fields, empty fields left out, Edit as JSON with an
    extra key, switching back and the line naming it, bad JSON, the server's error,
    and the textarea with every attribute archived.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-258): fill test attributes from the schema`.

- [ ] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `features/admin-ui/README.md` and `.cycles/README.md`.
  - Commit: `docs(CQR-258): record the as-built test attributes form`.

- [ ] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/build-rules-from-attributes`.
  - Move CQR-258 to In Review and link the PR.
  - Commit: `docs(CQR-258): hand off the cycle`.
