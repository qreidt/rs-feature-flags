# Tasks: Reorder targeting rules

CQR-218. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/reorder-targeting-rules`, cut from
`feat/edit-and-delete-a-targeting-rule`. One commit per task, with its checkbox update
in the same commit.

- [x] **1. Move a rule up or down**
  - Move CQR-218 to In Progress in Linear when this task starts.
  - Write the tests of approach 5 and see them fail.
  - Add the route, `rules::position::update`, `MoveRule` and `Direction` per
    approaches 1 to 3.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-218): move a targeting rule up or down`.
  - Result, 2026-12-05: CQR-218 moved to In Progress. 8 tests, run before the `src`
    changes: 7 failed with 404s, and the not-found one passed through the fallback
    route. Built per approaches 1 to 3. `Direction` derives `Serialize` too, which
    `Enum` needs. Neither risk happened: the model builder has `lock_for_update`, and
    the two rules come out of the list with `swap_remove`, the lower index first, so
    `update!` gets plain bindings. With the ownership call removed, the not-found test
    fails, so it tests the check. `cargo test` passes 126. `clippy` and `fmt --check`
    are clean.

- [x] **2. Add the move buttons**
  - Move up and Move down on each rule of `Flags/Show` per approach 4.
  - Done when: `npm run types:check`, `npm run check`, `npm test` and `npm run build`
    pass.
  - Commit: `feat(CQR-218): reorder rules from the flag page`.
  - Result, 2026-12-05: built per approach 4. The buttons sit in one group at the end
    of each rule's line, with a comment saying why the end buttons are `invisible`
    rather than left out. The block's rule URLs share one `rulesUrl`. No new frontend
    tests: the logic is two index checks. `npm test` passes 49 in the repo.
    `types:check`, `check` and `build` pass.

- [x] **3. Check it in the browser**
  - On the flag page with three rules in one environment: no Move up on the first and
    no Move down on the last, moves in both directions, the scroll position kept, the
    order after a reload, and another environment's rules untouched. Light and dark.
  - Commit: `docs(CQR-218): record the browser check`.
  - Result, 2026-12-05, in the built-in browser against `npm run dev`, signed in again
    after the restart, on `checkout-redesign` in `development` with three rules:
    - Computed styles: rule 1's Move up and rule 3's Move down are `hidden`, as are
      both on `staging`'s only rule. The rest are visible, and the arrows line up in
      columns before each "Edit".
    - In dark mode, "`plan` is `team`", stuck behind an "Everyone gets `false`" rule
      where it could never match, moved up to 2. Moving it down again put it back at 3,
      with `scrollY` 372 before and after the click, so the scroll position holds.
    - After a reload, in light mode, the order was the same and `staging`'s rule hadn't
      moved. Moving rule 3 up again worked there too.
    - The console had only refused connections from loads during the server restart.

- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-218): record the as-built reordering`.
  - Result, 2026-12-05: `architecture.md` has a CQR-218 block under Frontend
    structure, with the sub-resource, the locked swap and the hidden end buttons, and
    the gates table reads 126. `product.md` adds reordering to feature 3. `roadmap.md`
    marks CQR-218 implemented. `README.md` adds it to the status and moves the build
    status to this branch. `.cycles/README.md` gains the entry, and
    `features/admin-ui/README.md` a design decision and the ticket row.

- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/edit-and-delete-a-targeting-rule`.
  - Move CQR-218 to In Review and link the PR.
  - Commit: `docs(CQR-218): hand off the cycle`.
  - Result, 2026-12-05: PR #16,
    https://github.com/qreidt/rs-feature-flags/pull/16, against
    `feat/edit-and-delete-a-targeting-rule`, stacked on #15. CQR-218 is In Review with
    the PR linked. `roadmap.md` and `.cycles/README.md` record the PR.
