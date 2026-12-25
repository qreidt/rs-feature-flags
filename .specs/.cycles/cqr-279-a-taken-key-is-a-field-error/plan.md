# Plan: Show the key error when two people create the same flag at once

CQR-279. Planned 2026-12-24. The brief is in [`request.md`](./request.md).

**Size:** small. One function, used by five handlers.

## Cause

Each form with a key checks it with the `unique` rule, which is a query that runs before the insert.
Two requests can both find the key free. The unique index on `key` then refuses the second insert,
and the handler returns the database's error as it is, which is a 500.

`flags`, `projects`, `environments`, `saved_groups` and `attributes` all have a `store` of this
shape, so I expect all five to answer 500.

## Approach

A function `key_taken` in `src/http/handlers/mod.rs` takes the error of a failed insert. When
`db::is_unique_violation` says the key is taken, it returns the form error with the text of the
`unique` rule. Any other error stays as it is. Each `store` passes its `create!` through it with
`map_err(key_taken)`.

It wraps the `create!` and not the whole transaction, so a unique index of another table can't be
reported as a taken key.

The transaction still rolls back, so the second request leaves no audit event behind.

## Tests

- `creating_one_key_twice_at_once_makes_one_flag` in `tests/concurrency.rs`, no longer ignored. It
  also checks the message now.
- `creating_one_key_twice_at_once_is_a_field_error` is new. It sends two requests to each of the
  other four forms while a lock holds back the inserts, and expects one saved form and one key error
  per pair.

## Docs

`architecture.md` gets the function in CQR-206's section, where the key rules are. The lines that
every pull request in this set would edit wait for the last one, CQR-281: the cycle index, the
`cargo test` row, the "Seven bugs" gap, and the note on ignored tests in `AGENTS.md`.

## Risks

- **The message is written twice**, in the framework's rule and here. A test compares the two, so a
  framework upgrade that rewords the rule fails it.
