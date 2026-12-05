# Tasks: Reorder targeting rules

CQR-218. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/reorder-targeting-rules`, cut from
`feat/edit-and-delete-a-targeting-rule`. One commit per task, with its checkbox update
in the same commit.

- [ ] **1. Move a rule up or down**
  - Move CQR-218 to In Progress in Linear when this task starts.
  - Write the tests of approach 5 and see them fail.
  - Add the route, `rules::position::update`, `MoveRule` and `Direction` per
    approaches 1 to 3.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-218): move a targeting rule up or down`.

- [ ] **2. Add the move buttons**
  - Move up and Move down on each rule of `Flags/Show` per approach 4.
  - Done when: `npm run types:check`, `npm run check`, `npm test` and `npm run build`
    pass.
  - Commit: `feat(CQR-218): reorder rules from the flag page`.

- [ ] **3. Check it in the browser**
  - On the flag page with three rules in one environment: no Move up on the first and
    no Move down on the last, moves in both directions, the scroll position kept, the
    order after a reload, and another environment's rules untouched. Light and dark.
  - Commit: `docs(CQR-218): record the browser check`.

- [ ] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-218): record the as-built reordering`.

- [ ] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/edit-and-delete-a-targeting-rule`.
  - Move CQR-218 to In Review and link the PR.
  - Commit: `docs(CQR-218): hand off the cycle`.
