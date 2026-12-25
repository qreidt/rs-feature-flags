# Plan: Lock the flag before a discard

CQR-274. Planned 2026-12-24. The brief is in [`request.md`](./request.md).

**Size:** small. One line in a handler and one new test.

## Cause

`flags::revisions::destroy` sets the draft to `discarded` without locking its flag. Everything
else that touches a draft takes that lock, then reads the draft. With a discard still saving, they
read the draft as open.

- A publish then updates the revision by id and puts the discarded draft live.
- An edit may do worse than wait: it could save its change into the draft that is being thrown
  away. The ticket doesn't mention this one, so check it before fixing.

## Approach

`destroy` calls `revisions::lock(&flag)` first in its transaction. The conditional update stays.
It is what turns a draft published meanwhile into a 404.

`revisions::lock` becomes `pub`. CQR-273's pull request makes the same change with the same text,
so the two merge in either order.

## Tests

In `tests/concurrency.rs`:

- `a_discard_right_before_a_publish_wins`, no longer ignored.
- `an_edit_right_behind_a_discard_opens_the_next_draft`, new. An edit arrives while a discard
  waits to save. The edit has to end up in the next draft, not in the discarded one.

## Docs

`architecture.md` gets the lock in CQR-245's section. The lines that every pull request in this
set would edit wait for the last one, CQR-281: the cycle index, the `cargo test` row, the "Seven
bugs" gap, and the note on ignored tests in `AGENTS.md`.

## Risks

- **Deadlock.** A publish takes the flag, then the revision. The discard now does too, so neither
  can hold what the other needs next.
