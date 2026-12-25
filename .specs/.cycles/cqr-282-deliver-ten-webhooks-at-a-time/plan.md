# Plan: Keep one hanging webhook receiver from holding up the others

CQR-282. Planned 2026-12-24. The brief is in [`request.md`](./request.md).

**Size:** small. No Rust changes.

## Cause

`queue:work` runs one job at a time unless told otherwise. A delivery to a receiver that never
answers takes the full 10 seconds of its timeout, and every other delivery waits behind it. Each
publish queues one such delivery per environment, so five publishes to three environments hold the
worker for 150 seconds.

## Approach

Run the worker with `--concurrency=10`. The framework takes the number only as an option of the
command, with no setting in the environment or the config, so it has to be right wherever the
command is written:

- `README.md` gets a section on running the app in production, with the worker's command.
- `npm run dev` starts its worker the same way.
- The load test's worker runs 10 at a time by default, so a plain `--only slow-webhook` tests what
  production runs. `--worker-concurrency` still changes it.

## The timeout stays at 10 seconds

The ticket asks to consider a shorter one. The Standard Webhooks spec, which the app follows for
its signatures, recommends 15 to 30 seconds, so 10 is short already. At 5 seconds, a receiver that
needs 6 would be marked as failed and get the same event five times.

What stays open is ten hanging deliveries at once, which four publishes to three environments can
cause. They fill the worker until the first one times out, so the others wait for up to 10 seconds.
That goes in the known gaps.

## Tests

- `node tests/load/run.mjs --only slow-webhook` passes at the default size.
- No new Rust test. The worker's concurrency is the framework's.

## Docs

`architecture.md` gets the worker's setting in CQR-262's section, and `tests/load/README.md` the new
default. The lines that every pull request in this set would edit wait for the last one, CQR-281:
the cycle index, the `cargo test` row, the known gaps, and the note on ignored tests in `AGENTS.md`.

## Risks

- **Deliveries can arrive out of order.** Two events for one webhook can now go out at the same
  time. Retries already caused this, and each body has its `occurred_at` and revision number.
