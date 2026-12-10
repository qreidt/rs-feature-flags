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

- [ ] **2. Word the events on the page and the flag**
  - Write `audit-events.test.ts` and see it fail.
  - Add `describeEvent`, the full page with its filters, the sidebar item and Recent
    changes, per approaches 3 and 4.
  - Check in the built-in browser as the seeded viewer and admin at 375 px and
    1280 px, light and dark: the log, each filter, a deleted subject, and the flag
    page's Recent changes.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-249): show the audit log`.

- [ ] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-249): record the as-built audit log page`.

- [ ] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/record-audit-events`, stacked on #47.
  - Move CQR-249 to In Review and link the PR.
  - Commit: `docs(CQR-249): hand off the cycle`.
