# Tasks: Add a targeting rule

CQR-216. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/add-a-targeting-rule`, cut from
`feat/show-each-environments-rules-on-the-flag-page`. One commit per task, with its
checkbox update in the same commit.

- [ ] **1. Store a rule from a validated request**
  - Move CQR-216 to In Progress in Linear when this task starts.
  - Write the tests of approach 6 and see them fail.
  - Add the routes, `rules::{create, store}`, `NewTargetingRule`, `NewCondition` and
    `FitsOperator` per approaches 1 and 2. `Operator` derives `Enum`,
    `evaluation::number` goes public, and `FitsValueType` names its field per
    approach 3. `create` renders a page that task 2 writes.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-216): store a targeting rule`.

- [ ] **2. Build the rule form**
  - `DefaultValueInput` takes `name`, `label` and `when`.
  - `components/targeting-rule-form.tsx` and `pages/Flags/Rules/Create.tsx` per
    approach 4, and "Add rule" on `Flags/Show` per approach 5.
  - Done when: `npm run types:check`, `npm run check`, `npm test` and `npm run build`
    pass.
  - Commit: `feat(CQR-216): add a targeting rule from a form`.

- [ ] **3. Check it in the browser**
  - On the seeded database, signed in as `test@example.com`: add and remove rows, add a
    rule with `in` lines and a numeric operator, see every error at once on a bad
    submit, add a rule in an environment with no row, and add one on a string, a
    number and a JSON flag. Light and dark.
  - Commit: `docs(CQR-216): record the browser check`.

- [ ] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-216): record the as-built rule form`.

- [ ] **5. Open the PR and update Linear**
  - Push the branch and open a PR against
    `feat/show-each-environments-rules-on-the-flag-page`.
  - Move CQR-216 to In Review and link the PR.
  - Commit: `docs(CQR-216): hand off the cycle`.
