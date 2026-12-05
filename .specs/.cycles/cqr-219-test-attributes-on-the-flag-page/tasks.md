# Tasks: Test attributes on the flag page

CQR-219. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/test-attributes-on-the-flag-page`, cut from
`feat/reorder-targeting-rules`. One commit per task, with its checkbox update in the
same commit.

- [x] **1. Evaluate a flag over HTTP**
  - Move CQR-219 to In Progress in Linear when this task starts.
  - Write the tests of approach 5 and see them fail.
  - Add the route, `flags::evaluations::store`, `EvaluateFlag` and `JsonObject` per
    approaches 1 and 2.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-219): evaluate a flag for posted attributes`.
  - Result, 2026-12-05: CQR-219 moved to In Progress. 7 tests in
    `tests/evaluations.rs`, run before the `src` changes: 6 failed with 404s, and the
    unknown-flag one passed through the fallback route. Built per approaches 1 and 2,
    with `definition` building each environment's `FlagDefinition` from the loaded row.
    The first risk didn't happen: `follow_redirects` carries the session, so
    `assert_inertia().flash(...)` reads the list on `Flags/Show`. The second is the
    browser's to show, in task 3. One addition, as-built
    note 1: `dont_flash(["attributes"])`, with an 8th test that failed first.
    `cargo test` passes 134. `clippy` and `fmt --check` are clean.

- [x] **2. Build the Test attributes section**
  - The types per approach 3 and the section per approach 4.
  - Done when: `npm run types:check`, `npm run check`, `npm test` and `npm run build`
    pass.
  - Commit: `feat(CQR-219): test attributes on the flag page`.
  - Result, 2026-12-05: built per approaches 3 and 4. The "Rule N" wording moved into
    `describeReason` in `lib/targeting-rules.ts`, with 5 test rows: off, default, two
    rule places, and "A rule" when the id isn't on the page. `npm test` passes 54 in
    the repo. `types:check`, `check` and `build` pass.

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
