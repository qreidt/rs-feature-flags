# Tasks: Add a targeting rule

CQR-216. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/add-a-targeting-rule`, cut from
`feat/show-each-environments-rules-on-the-flag-page`. One commit per task, with its
checkbox update in the same commit.

- [x] **1. Store a rule from a validated request**
  - Move CQR-216 to In Progress in Linear when this task starts.
  - Write the tests of approach 6 and see them fail.
  - Add the routes, `rules::{create, store}`, `NewTargetingRule`, `NewCondition` and
    `FitsOperator` per approaches 1 and 2. `Operator` derives `Enum`,
    `evaluation::number` goes public, and `FitsValueType` names its field per
    approach 3. `create` renders a page that task 2 writes.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-216): store a targeting rule`.
  - Result, 2026-12-05: CQR-216 moved to In Progress. 13 tests, run against the code
    without this task's `src` changes: 11 failed, and the 404 one passed through the
    fallback route. Built per approaches 1 to 3, with three deltas, as-built notes 1 to
    3: `attribute` is an `Option<String>`, an unknown operator has its own test, and a
    one-line `Flags/Rules/Create.tsx` exists so the page test passes before task 2.
    `Operator` gained `takes_a_list` and `is_numeric`. `cargo test` passes 111.
    `clippy`, `fmt --check`, `types:check` and `check` are clean.

- [x] **2. Build the rule form**
  - `DefaultValueInput` takes `name`, `label` and `when`.
  - `components/targeting-rule-form.tsx` and `pages/Flags/Rules/Create.tsx` per
    approach 4, and "Add rule" on `Flags/Show` per approach 5.
  - Done when: `npm run types:check`, `npm run check`, `npm test` and `npm run build`
    pass.
  - Commit: `feat(CQR-216): add a targeting rule from a form`.
  - Result, 2026-12-05: built per approaches 4 and 5, with one simplification, as-built
    note 5: the condition rows are not named inputs at all. They live in state, and
    `transform` adds them as `conditions`, so the second risk can't happen.
    `takesList`, `valuesText` and `valuesFromText` moved into
    `lib/targeting-rules.ts` with 11 test rows, since the edit form needs the inverse.
    Switching an operator converts the typed text between a list and one value.
    `npm test` passes 49 in the repo. `types:check`, `check` and `build` pass.

- [x] **3. Check it in the browser**
  - On the seeded database, signed in as `test@example.com`: add and remove rows, add a
    rule with `in` lines and a numeric operator, see every error at once on a bad
    submit, add a rule in an environment with no row, and add one on a string, a
    number and a JSON flag. Light and dark.
  - Commit: `docs(CQR-216): record the browser check`.
  - Result, 2026-12-05, in the built-in browser against `npm run dev`:
    - A submit with a blank attribute, an `in` with no lines and `is greater than`
      with `abc` showed "The attribute field is required.", "Enter at least one
      value." and "Enter a number." at once, each under its own row.
    - Switching a row to "is one of" swapped in the textarea and kept the text. A third
      row added and removed cleanly.
    - `new-checkout` in `staging`, which had no row: saved "If `country` is one of
      `BR`, `PT` and `age` is greater than `17`, serve `true`". The row was created
      off, so the rule shows dimmed under "Off".
    - `max-upload-mb` in `production`, the only row removed: "No conditions. This rule
      matches everyone." showed, and serving `100` saved as "1. Everyone gets `100`"
      above "Everyone else gets `25`".
    - `pricing-config` in `development`: `{"plans": ["pro"` failed with "The value
      must be valid JSON." and kept the row. A valid object saved and shows compact.
    - `welcome-message` in `staging`: `email` contains `@acme.com` serving a string
      saved, with its description under the sentence.
    - The boolean and number rules were checked in dark mode, the JSON and string ones
      in light. The console had no errors from these pages, only refused connections
      from earlier loads while a second dev server's Vite was down.

- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-216): record the as-built rule form`.
  - Result, 2026-12-05: `architecture.md` has a CQR-216 block under Frontend structure,
    with the routes, the input, why `attribute` is an `Option`, `FitsValueType`'s
    message and the form. Its Data and Evaluation sections note `Operator`'s `Enum`
    derive and the public `evaluation::number`, and the gates table reads 111 and 49.
    `product.md` adds the form to feature 3. `roadmap.md` marks CQR-216 implemented.
    `README.md` adds it to the status and moves the build status to this branch.
    `.cycles/README.md` gains the entry, and `features/admin-ui/README.md` a design
    decision and the ticket row.

- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against
    `feat/show-each-environments-rules-on-the-flag-page`.
  - Move CQR-216 to In Review and link the PR.
  - Commit: `docs(CQR-216): hand off the cycle`.
  - Result, 2026-12-05: PR #14,
    https://github.com/qreidt/rs-feature-flags/pull/14, against
    `feat/show-each-environments-rules-on-the-flag-page`, stacked on #13. CQR-216 is
    In Review with the PR linked. `roadmap.md` and `.cycles/README.md` record the PR.
