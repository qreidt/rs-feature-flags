# Plan: Tell every open stream about a publish within 5 seconds

CQR-281. Planned 2026-12-24. The brief is in [`request.md`](./request.md).

**Size:** small.

## What CQR-283 already did

The ticket asks for the finished body and its ETag once per publish, in each process's memory, with
streams that only read the ETag. CQR-283 built that as `Payloads`, because reads needed the same. In
its load test all 5,000 streams heard within a second, against 26% within 5 seconds before.

So this cycle proves the rest of the criteria and guards the result.

## Test

`every_stream_on_two_instances_hears_of_a_change_once` in `tests/concurrency.rs` opens 100 streams on
each of two instances. It will also count how often one instance reads the flags for them. That is
once for the change, and once more when the streams end two hours later, since a payload stays in
memory for an hour. If each stream worked out its own ETag, as they did before, it would be up to 200.

## Load tests

- `--only streams`, at the large size.
- `--size medium --only payloads,publish-storm`, as the ticket asks.
- `--only publish-storm`, at the large size. The ticket's worst row, 0 of 60 publishes, is from there,
  though its criteria don't ask for it.

## Docs

The lines that every cycle of this set would have changed, once, for all of them:

- `.specs/.cycles/README.md`: an entry for each cycle.
- `architecture.md`: the `cargo test` row, and the known gaps that are fixed or have new numbers. It
  also still lists a crash when a webhook is saved with no event ticked, which #72 fixed.
- `.specs/README.md`: this set, and the build status.
- `AGENTS.md`: the concurrency tests have no ignored ones any more.
- Every page that says the dashboard is in review or the stress tests aren't pushed. #71 and #74 are
  merged.

The counts come from a local merge of every open branch, since no single branch has all the tests.

## Risks

- **The docs describe all ten pull requests as built.** Until the others are merged they are ahead of
  the code, so this one has to be merged last.
