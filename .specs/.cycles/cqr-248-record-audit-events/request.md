# Request: Record every admin change in an audit log

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-248](https://linear.app/cqr/issue/CQR-248/record-every-admin-change-in-an-audit-log), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 5 of 6 for feature 8, Revisions and audit log. Created 2026-12-07. |
| **Branch**       | `feat/record-audit-events`, cut from `feat/history-and-restore` at `a33f2f8`. The PR targets that branch, stacked on #46.                        |
| **User framing** | "Start implementing each one of issues for this item. For each of them: create a cycle with plan.md and tasks.md, start implementing each task inside the cycle, commit after each of them, create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature, server only. A table, a model, one recording function, and a call in every write handler.                                              |
| **Size**         | Small to medium. The ticket estimates 4 hours.                                                                                                   |
| **Blocked by**   | [CQR-247](https://linear.app/cqr/issue/CQR-247/browse-past-revisions-and-restore-one), PR #46, and CQR-243, the last write it records.          |
| **Blocks**       | [CQR-249](https://linear.app/cqr/issue/CQR-249/show-the-audit-log-at-audit-log), which shows the events.                                       |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/PckJDq6KoTzApU7QkXrinJ |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

Every change made in the admin leaves a record of who did what, to what, and when.
Step 6 shows it.

## Decisions (from the ticket)

1. `audit_events`: `id`, `user_id` (nullable, null on delete), `user_name` (copied, so
   a removed user's events still read well), `action` (such as `flag.created` or
   `revision.published`), `subject_type`, `subject_id`, `subject_label` (the key or
   name at the time), `details` (`jsonb`) and `created_at`. No route or code updates or
   deletes an event.
2. `audit::record(&user, action, subject, details)` in `src/actions/audit.rs`.
   Handlers call it after a write succeeds, inside the write's transaction where it has
   one. Model events can't do it: they don't know who's signed in.
3. Recorded now: flags created, updated and deleted; drafts opened, discarded,
   published (with the comment) and restored; environments, SDK connections and
   projects created, updated and deleted; API keys created and deleted; users' roles
   changed and users removed; invitations created, revoked and accepted. Features 9 to
   11 record their own.
4. `details` holds what changed, such as `{"role": {"from": "viewer", "to": "editor"}}`
   or a published revision's number and diff summary. Never a secret, a token or a
   password hash.
5. Test attributes and `POST /api/evaluations` aren't recorded: they read, and the API
   has no user.

Files from the ticket: a `create_audit_events_table` migration, `src/models/audit_event.rs`
and `mod.rs`, `src/actions/audit.rs` and `mod.rs`, the write handlers under
`src/http/handlers/`, and `tests/audit_log.rs`.

## Acceptance criteria

- [ ] Each listed action records one event with its user, subject and details
- [ ] A failed or denied write records nothing
- [ ] A removed user's events keep their name
- [ ] No event's details hold an API key secret, an invitation token or a password
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
