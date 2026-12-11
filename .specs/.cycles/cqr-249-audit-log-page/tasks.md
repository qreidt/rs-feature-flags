# Tasks: Show the audit log at /audit-log

CQR-249. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/audit-log-page`, cut from `feat/record-audit-events`. One commit per
task, with its checkbox update in the same commit.

- [x] **1. List the events**
  - Move CQR-249 to In Progress in Linear when this task starts.
  - Write the `tests/audit_log.rs` page tests and see them fail.
  - Add `audit_events::index`, its route and filter, the links, and the flag page's
    `recent_events`, per approaches 1 and 2, with a first `AuditLog/Index`.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-249): list the audit events`.
  - Result, 2026-12-10: five page tests in `tests/audit_log.rs` pass, 14 there in all. `links` maps event ids to URLs through one `existing!` query per subject type on the page. `AuditLog/Index` is a heading for now; task 2 fills it. 389 cargo tests pass, with the Rust gates.

- [x] **2. Word the events on the page and the flag**
  - Write `audit-events.test.ts` and see it fail.
  - Add `describeEvent`, the full page with its filters, the sidebar item and Recent
    changes, per approaches 3 and 4.
  - Check in the built-in browser as the seeded viewer and admin at 375 px and
    1280 px, light and dark: the log, each filter, a deleted subject, and the flag
    page's Recent changes.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-249): show the audit log`.
  - Result, 2026-12-10: 32 rows in `audit-events.test.ts` pass, one per action plus the flag page's short forms and an unknown action. `components/event-sentence.tsx` renders the parts and links the subject. Checked in the built-in browser as the seeded admin at 1280 px light on the local database: the empty state, then a draft opened and discarded and a project created and deleted read as four sentences newest first, the flag linked and the deleted project plain. Then, as the seeded viewer at 1280 px dark and 375 px light and dark, with no sideways scroll or console errors: Audit log last in the sidebar; Projects narrowing to the two project events and surviving a reload; Ana Souza added on top keeping the subject and reading "No events match"; the flag page's Recent changes in the short form, its link opening `?flag=checkout-redesign` with "Show every flag", which cleared it. The Rust and npm gates pass.

- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-249): record the as-built audit log page`.
  - Result, 2026-12-10: `architecture.md` has a CQR-249 block under Data, 389 cargo and 202 npm tests; `product.md`, `roadmap.md` (CQR-248 in review as #47, CQR-249 built, feature 8 built) and `.specs/README.md` say feature 8 is built and in review; `.cycles/README.md` adds this cycle; `features/admin-ui/README.md` the audit log page and Recent changes. Task 2's result now records the rest of the browser check.

- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/record-audit-events`, stacked on #47.
  - Move CQR-249 to In Review and link the PR.
  - Commit: `docs(CQR-249): hand off the cycle`.
  - Result, 2026-12-10: pushed `feat/audit-log-page` and opened
    [PR #48](https://github.com/qreidt/rs-feature-flags/pull/48) against
    `feat/record-audit-events`, stacked on #47. CQR-249 is In Review with the PR linked.
    This ends feature 8: CQR-244 to CQR-249 are PRs #43 to #48, each against the one
    before it, the first against #42. None is merged.
