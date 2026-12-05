# Tasks: Test attributes on the flag page

CQR-219. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/test-attributes-on-the-flag-page`, cut from
`feat/reorder-targeting-rules`. One commit per task, with its checkbox update in the
same commit.

- [ ] **1. Evaluate a flag over HTTP**
  - Move CQR-219 to In Progress in Linear when this task starts.
  - Write the tests of approach 5 and see them fail.
  - Add the route, `flags::evaluations::store`, `EvaluateFlag` and `JsonObject` per
    approaches 1 and 2.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-219): evaluate a flag for posted attributes`.

- [ ] **2. Build the Test attributes section**
  - The types per approach 3 and the section per approach 4.
  - Done when: `npm run types:check`, `npm run check`, `npm test` and `npm run build`
    pass.
  - Commit: `feat(CQR-219): test attributes on the flag page`.

- [ ] **3. Check it in the browser**
  - On `checkout-redesign`: `{"country": "BR"}` and `{"country": "US"}`, an off
    environment with a matching rule, a bad JSON error, the textarea keeping its text,
    and the rule number matching the list after a reorder. Light and dark.
  - Commit: `docs(CQR-219): record the browser check`.

- [ ] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-219): record the as-built attribute testing`.

- [ ] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/reorder-targeting-rules`.
  - Move CQR-219 to In Review and link the PR.
  - Commit: `docs(CQR-219): hand off the cycle`.
