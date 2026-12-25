# Plan: Keep too many evaluations from killing the app

CQR-280. Planned 2026-12-24. The brief is in [`request.md`](./request.md).

**Size:** small.

## Cause

Each `POST /api/evaluations` reads every flag, live revision, row, rule and saved group from the
database. In CQR-283's load test that took 13 ms of database time for each request, so the
database's 2 CPUs end at about 150 a second. The requests past that wait, each with its own copy of
the 1,000 flags once it gets them, and nothing limits how many wait.

## Evaluate from the payload in memory

`Payloads` keeps the finished JSON of each environment and project. It will also keep the `Payload`
that the JSON was written from, and the handler evaluates from that. The five queries go. One stays,
which finds the API key, so a deleted key is still a 401 at once.

An evaluation then sees a change when the payload does, right after the commit. While Redis is down
it answers from memory too, so a change made meanwhile shows up once Redis is back.

## Cap the evaluations that run at once

A middleware takes a slot from a semaphore for the length of the request. With no slot free it
answers 503 with `Retry-After: 1`.

- **It runs before the guard.** Requests that wait for the database to find their key take memory
  too, most of all while the database is slow.
- **503, not 429.** The caller did nothing wrong, the app is busy with everyone's requests. A load
  balancer can also send a 503 on to another instance.
- **It refuses at once instead of queueing.** The requests with a slot already wait for each other,
  since evaluating is CPU work.
- **A refusal isn't logged.** Laravel logs every 5xx that comes from an error, and at hundreds a
  second that takes CPU from the evaluations. So the middleware returns a plain response.
- **A refusal doesn't count as one of the key's requests.** The handler names the reader, and it
  never runs.

The limit is a constant, per process. The more requests share the CPUs, the longer each one takes,
so it comes from the CPU time of one evaluation, measured with 1,000 flags in task 3. It should keep
a full house within the 250 ms, with room to spare.

## Tests

In `tests/api_evaluations.rs`:

- An evaluation answers from the payload in memory, so a row changed behind the app's back doesn't
  show.
- With every slot taken, the answer is a 503 with `Retry-After`. Nothing is reported or counted, and
  the next request goes through once a slot is free.

The existing 13 tests cover the answers, the 401s and the 422s.

## Load tests

- `--only evaluations`, for the first criterion.
- `--only evaluations --evaluations` with a rate past what the app can answer, to see it refuse some
  and stay up. The first criterion alone may pass without the cap.
- `--only breaking-point`, for the second.

## Docs

`architecture.md`: CQR-232's section, a section for this cycle, and the gap about the missing rate
limit. The lines that every pull request in this set would edit wait for CQR-281.

## Risks

- **One key can still take every slot.** The cap protects the app, not one caller from another.
- **Each process keeps the parsed payload beside its JSON**, a few MB for each environment and
  project that apps read, with 1,000 flags.
