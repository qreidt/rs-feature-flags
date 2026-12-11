# Tasks: Record every admin change in an audit log

CQR-248. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/record-audit-events`, cut from `feat/history-and-restore`. One commit
per task, with its checkbox update in the same commit.

- [x] **1. Record flag and revision changes**
  - Move CQR-248 to In Progress in Linear when this task starts.
  - Write the flag, revision, denied-write and removed-user tests in
    `tests/audit_log.rs`, and see them fail.
  - Add the migration, `AuditEvent`, `audit::record`, `Audited` and the changes
    builder, and record in the flag handlers and the revision functions and handlers,
    per approaches 1 and 2 and the table's first rows.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-248): record flag and revision changes`.
  - Result, 2026-12-10: five tests in `tests/audit_log.rs` pass. `#[model]` took a model with `created_at` alone; `record` sets it. `Audited` is written by a small `audited!` macro. A restore records `revision.restored` with both numbers, not a `revision.opened` too; `revisions::draft` records the openings. A publish wraps `revisions::publish` and its record in an outer transaction, which nests as a savepoint. `flags::update` records `flag.updated` only when a label changed. 380 cargo tests pass, with the Rust gates.

- [x] **2. Record every other admin change**
  - Write the environment, connection, project, API key, user and invitation tests,
    with the secret and token checks, and see them fail.
  - Record in the rest of the table's handlers.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-248): record every other admin change`.
  - Result, 2026-12-10: four more tests in `tests/audit_log.rs` pass, nine in all: environments, connections and projects in one run; API keys with the secret absent; a role change and a removal; invitations created, accepted by the new user and revoked, with the token and password absent. Every write handler records inside a transaction, new ones where it had none. An update that changes nothing records nothing, for connections, projects, environments and roles as for flags. 384 cargo tests pass, with `cargo clippy --all-targets` and `cargo fmt --check`.

- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`. No page changes, so `features/admin-ui/README.md` stays.
  - Commit: `docs(CQR-248): record the as-built audit events`.
  - Result, 2026-12-10: `architecture.md` has a CQR-248 block under Data and 384 cargo tests; `product.md`, `roadmap.md` (CQR-247 in review as #46, CQR-248 built) and `.specs/README.md` mention the audit events; `.cycles/README.md` adds this cycle. The local database is migrated for the new table.

- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/history-and-restore`, stacked on #46.
  - Move CQR-248 to In Review and link the PR.
  - Commit: `docs(CQR-248): hand off the cycle`.
  - Result, 2026-12-10: pushed `feat/record-audit-events` and opened
    [PR #47](https://github.com/qreidt/rs-feature-flags/pull/47) against
    `feat/history-and-restore`, stacked on #46. CQR-248 is In Review with the PR linked.
    Not merged.
