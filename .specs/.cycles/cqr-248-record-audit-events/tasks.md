# Tasks: Record every admin change in an audit log

CQR-248. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/record-audit-events`, cut from `feat/history-and-restore`. One commit
per task, with its checkbox update in the same commit.

- [ ] **1. Record flag and revision changes**
  - Move CQR-248 to In Progress in Linear when this task starts.
  - Write the flag, revision, denied-write and removed-user tests in
    `tests/audit_log.rs`, and see them fail.
  - Add the migration, `AuditEvent`, `audit::record`, `Audited` and the changes
    builder, and record in the flag handlers and the revision functions and handlers,
    per approaches 1 and 2 and the table's first rows.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-248): record flag and revision changes`.

- [ ] **2. Record every other admin change**
  - Write the environment, connection, project, API key, user and invitation tests,
    with the secret and token checks, and see them fail.
  - Record in the rest of the table's handlers.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-248): record every other admin change`.

- [ ] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`. No page changes, so `features/admin-ui/README.md` stays.
  - Commit: `docs(CQR-248): record the as-built audit events`.

- [ ] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/history-and-restore`, stacked on #46.
  - Move CQR-248 to In Review and link the PR.
  - Commit: `docs(CQR-248): hand off the cycle`.
