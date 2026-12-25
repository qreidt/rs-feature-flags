# Plan: Allow only one pending invitation per email

CQR-278. Planned 2026-12-24. The brief is in [`request.md`](./request.md).

**Size:** small. One handler, one statement of SQL.

## Cause

`invitations::store` looks for a pending invitation, then opens a transaction and inserts the new
one. Two requests can both look before either inserts, and nothing in the database stops the second
insert.

## Approach

The transaction in `store` starts first and takes `pg_advisory_xact_lock(hashtext(email))`. The two
checks, for a user and for a pending invitation, move inside it, after the lock. Requests for one
email take turns, so the second finds what the first left and gets the error that the form already
shows for a pending invitation.

PostgreSQL releases the lock when the transaction ends, however it ends. Two emails whose hashes
collide only wait for each other.

This is the first raw SQL in `src/`, because the query builder has no advisory locks.
`cache::lock` would avoid it, but it expires on a timer and depends on the cache store, which
CQR-283 moves to Redis.

## Tests

- `inviting_one_email_twice_at_once_leaves_one_invitation` in `tests/concurrency.rs`, no longer
  ignored. Two admins invite one email at once, one gets the link and the other the field error.
- `a_pending_invitations_email_is_a_field_error` in `tests/invitations.rs` already invites an email
  whose invitation expired. It stays as it is.

## Docs

`architecture.md` gets the lock in CQR-238's section. The lines that every pull request in this set
would edit wait for the last one, CQR-281: the cycle index, the `cargo test` row, the "Seven bugs"
gap, and the note on ignored tests in `AGENTS.md`.

## Risks

- **A refused form now opens a transaction.** It writes nothing and rolls back.
