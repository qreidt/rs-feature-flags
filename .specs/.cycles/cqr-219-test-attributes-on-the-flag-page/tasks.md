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

- [x] **3. Check it in the browser**
  - On `checkout-redesign`: `{"country": "BR"}` and `{"country": "US"}`, an off
    environment with a matching rule, a bad JSON error, the textarea keeping its text,
    and the rule number matching the list after a reorder. Light and dark.
  - Commit: `docs(CQR-219): record the browser check`.
  - Result, 2026-12-05, in the built-in browser against `npm run dev`, signed in again
    after the restart. The local data isn't the seed's any more, so the seeded
    `BR`/`US` case is left to `the_seeded_rule_serves_brazil_and_not_the_us`:
    - Light mode, `checkout-redesign`, `{"country": "BR", "age": 30}`: `development`
      `true` by Rule 1, and `staging` and `production` "No value", Off. `staging` is
      off with a rule that matches those attributes, so off wins as it should.
    - The textarea kept its text and `scrollY` stayed at 1011, so the second risk
      didn't happen: `preserveState` keeps the uncontrolled textarea.
    - `{"country": "US", "plan": "team"}`: `false` by Rule 2. After moving rule 1 down,
      the results cleared and the same text gave Rule 1, the number the list shows.
      The order was moved back after.
    - Dark mode, `{"country": "BR"` unclosed: "Enter a JSON object, such as
      {"country": "BR"}." under the red textarea, the text kept.
    - Dark mode, `welcome-message` with `staging` turned on for the check:
      `{"email": "ana@other.com"}` got `"Welcome back!"`, Default value, and
      `{"email": "ana@acme.com"}` got `"Welcome, Acme team!"`, Rule 1. `staging` was
      turned back off after.
    - The label is tied to the textarea through `aria-labelledby`. The console had
      only refused connections from loads during the server restart.

- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-219): record the as-built attribute testing`.
  - Result, 2026-12-05: `architecture.md` has a CQR-219 block under Frontend
    structure, with the route, the input, the flash data, how attributes stay out of
    URLs, logs and old input, and the section. Its Evaluation section points to the
    new use, and the gates table reads 134 and 54. `product.md` adds attribute testing
    to feature 3. `roadmap.md` and `README.md` now say feature 3 is implemented in
    seven stacked PRs, all in review, and the build status moves to this branch.
    `.cycles/README.md` gains the entry, and `features/admin-ui/README.md` a design
    decision and the ticket row.

- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/reorder-targeting-rules`.
  - Move CQR-219 to In Review and link the PR.
  - Commit: `docs(CQR-219): hand off the cycle`.
  - Result, 2026-12-05: PR #17,
    https://github.com/qreidt/rs-feature-flags/pull/17, against
    `feat/reorder-targeting-rules`, stacked on #16. CQR-219 is In Review with the PR
    linked. `roadmap.md` and `.cycles/README.md` record the PR.
