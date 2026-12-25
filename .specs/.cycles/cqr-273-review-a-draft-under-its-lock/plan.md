# Plan: Review a draft under its flag's lock

CQR-273, with CQR-276 folded in. Planned 2026-12-24. The brief is in [`request.md`](./request.md).

**Size:** small. One handler and one new test.

## Cause

`publications::store` reviews the draft, authorizes the user and builds the audit summary before
`revisions::publish` locks the flag. A change queued in front of the publish commits into the
draft in between, so it goes live unreviewed and unauthorized, and nothing records it.

## Approach

`publications::store` does all of it inside one `db::transaction`:

1. Lock the flag with `revisions::lock`, which becomes `pub`.
2. Read the revision again. Anything but a draft is a 404.
3. Review it, 422 with nothing to publish, and authorize `FlagPolicy::publish`, as today.
4. Publish, record the audit event and queue the webhooks, as today.

This holds because every write to a draft calls `revisions::draft` inside its own transaction,
and that takes the same lock: the switch, the default value, and creating, editing, deleting,
moving or rolling out a rule. A discard doesn't take it yet, which is CQR-274.

`revisions::publish` keeps its own lock and its own 404, because `tests/flags.rs` calls it
directly. The second lock in the same transaction costs one query and never waits.

A publish refused with a 403, 404 or 422 rolls back a transaction that wrote nothing.

## Tests

All in `tests/concurrency.rs`, and all three fail before the fix:

- `an_editors_publish_never_carries_a_production_change`, no longer ignored.
- `a_publish_records_every_change_it_makes_live`, no longer ignored.
- `a_publish_tells_webhooks_every_change_it_makes_live`, new. An admin publishes a `staging`
  change while a `production` switch waits in front of it. The queued `flags.published` bodies
  name both environments.

## Docs

This set ends in ten pull requests, and seven of them target `main`. Each one updates the
`architecture.md` section it changes. The lines that all ten would edit wait for the last one,
CQR-281, so the others don't conflict with each other: the cycle index, the `cargo test` row, the
"Seven bugs" gap, and the note on ignored tests in `AGENTS.md`.

## Risks

- **A longer lock.** The review's queries now run while the flag is locked. They read one flag's
  revisions, and only writes to that same flag wait for them. Apps never take this lock.
