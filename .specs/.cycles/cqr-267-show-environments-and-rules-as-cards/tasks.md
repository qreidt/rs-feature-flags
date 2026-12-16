# Tasks: Show environments and rules as cards

CQR-267. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `feat/rules-as-cards`, cut from `feat/flag-page-tabs`. One commit per task, with its
checkbox update in the same commit.

- [x] **1. Split the Overview into two cards**
  - Build approach 1. The rules keep their sentences.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-267): put environments and rules in two cards`.
  - Result, 2026-12-16: `LinkTabs`, the environment tabs and the Test page's two tabs share
    `tabClass`. A flag with no rules says "No rules. Everyone gets the default value" in the
    last row, where the canvas says it twice. The rows are read once, in `Flags/Show`. All
    seven gates pass, with 505 cargo tests and 367 Vitest. Looked at in the browser at
    1280 px.
- [x] **2. Draw each rule as a card**
  - Write the `targeting-rules` tests. See them fail, then build approach 2.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-267): show each rule as a card`.
  - Result, 2026-12-16: 15 of the 17 new `targeting-rules` cases failed first, then passed. The
    two that already passed pin what the review relies on: a short list, and no limit. The
    percentage field keeps only an unsaved edit in its state. Without that, the card outlives a
    discarded draft and keeps showing the draft's percentage. A condition holds at most 100
    values, so the longest line ends in "and 96 more". All seven gates pass, with 505 cargo
    tests and 384 Vitest. In the browser: a percentage saved, refused and typed back, and the
    open tab kept after a save, a move and a switch.
- [x] **3. Mark new and edited rules**
  - Write `lib/rule-marks.test.ts`. See it fail, then build approach 3.
  - Check the Overview in the built-in browser at 375 px and 1280 px, light and dark, as the
    seeded viewer, editor and admin: switches, order, percentages, the open tab, a list of
    204 IDs, JSON values, marks against the review, and no environments.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-267): mark a draft's new and edited rules`.
  - Result, 2026-12-16: the ten `ruleMark` cases failed first, then passed. `sentenceOf` had no
    use left, so its shape moved into `lib/rule-marks.ts` instead of `targeting-rules.ts`. All
    seven gates pass, with 505 cargo tests and 394 Vitest.
  - Checked in the built-in browser at 1280 px and 375 px, light and dark. As an editor: a
    draft that edits, adds and moves rules has the marks the review lists; a saved
    percentage marks its rule; the live view is read-only; a discard brings back the live
    percentage; the open tab stays through all of it. A list of 100 IDs takes one line. As an
    admin: the production switch and the arrow keys on the tabs. As a viewer: states and no
    controls. No environments and the schema warning were checked with props forced in the
    page, since the dev data has neither.
  - Two phone fixes came out of it. A card's title has a line of its own under the buttons,
    and a row of tabs scrolls to the current one, the flag's own four included.
- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `roadmap.md`, `.specs/README.md`, `features/admin-ui/README.md`,
    `features/admin-ui/redesign.md`, `.cycles/README.md`, and `product.md` if it names what
    changed.
  - Commit: `docs(CQR-267): record the as-built cards`.
  - Result, 2026-12-16: updated the six files, and `product.md`, which described the rules as
    sentences under their switches.
- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/flag-page-tabs`, stacked on #65.
  - Move CQR-267 to In Review and link the PR.
  - Commit: `docs(CQR-267): hand off the cycle`.
  - Result, 2026-12-16: [PR #66](https://github.com/qreidt/rs-feature-flags/pull/66) against
    `feat/flag-page-tabs`. CQR-267 is In Review with the PR linked. Merging is the user's
    call.
