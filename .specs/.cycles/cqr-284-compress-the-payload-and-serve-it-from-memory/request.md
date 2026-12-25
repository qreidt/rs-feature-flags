# Request: Compress the SDK payload, and serve it from memory

|                  |                                                                                          |
|------------------|------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-284](https://linear.app/cqr/issue/CQR-284/compress-the-sdk-payload-and-make-it-smaller) and [CQR-285](https://linear.app/cqr/issue/CQR-285/prepare-the-sdk-payload-at-publish-so-reads-never-check-for-a-new), team `CQR`, project "rs-feature-flags". |
| **Branch**       | `feat/compress-the-payload-and-serve-it-from-memory`, cut from `main`. One PR for both issues. |
| **User framing** | "I need you to take a look at CQR-285 and CQR-284. I think you can implement both at the same time. Start by writing a cycle with a request.md, plan and tasks. After I review them, I want you to implement one task at a time. Remember to commit after finishing each task" |
| **Type**         | Performance, and reads that outlast a PostgreSQL or Redis outage.                        |
| **Size**         | Large.                                                                                   |
| **Blocked by**   | Nothing. CQR-281 and CQR-283, which this builds on, are merged.                          |
| **Blocks**       | Nothing.                                                                                 |
| **Refined**      | One round, the review of the plan on 2026-12-25. Two questions, two answers, folded in below. |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

With 1,000 flags an app downloads about 43 KB instead of 597 KB, and a read is answered from the
app's memory, with no call to PostgreSQL or Redis.

Today the endpoint sends plain JSON. In the large load test that's 2.4 Gbit/s, and about 20 Gbit/s
when a publish every second makes nearly every read a full download. Each read also asks PostgreSQL
for its client key and Redis for the payload's version. At 5,000 reads a second that costs 0.37 CPU
in PostgreSQL and 0.2 in Redis, and it ties every read to both servers. When the outage test stopped
PostgreSQL for 10 seconds, reads waited up to 11.

## Decisions (from the tickets)

CQR-284:

1. Compress once per build, in `payloads.rs`, and keep the plain and the gzip copy. Send gzip when
   `Accept-Encoding` allows it. Not tower-http's `CompressionLayer`, which compresses on every read.
2. The ETag is weak, `W/"…"`, with the same text in the gzip response, the plain one and the stream's
   event. The SDK compares them character by character.
3. `Vary` names `Accept-Encoding`, next to the names CORS puts there.
4. Leave out repeated and empty fields. An app gets JSON that today's SDK can't read only if it asks
   for it.
5. Send saved groups on their own URL and ETag. An app never uses new flags with old groups.

CQR-285:

6. A publish raises the version first. Then the new payloads are built and stored in Redis, with that
   version and a time limit. An older payload never replaces a newer one there.
7. Every running copy of the app loads them, and compares its version with Redis once a second.
8. Only the payloads that an SDK connection or an API key uses are built. One change ends in one
   build, however many events it fires.
9. A read whose payload isn't in memory gets it from Redis, or from PostgreSQL when Redis has none. A
   client key that isn't in memory gets one lookup in PostgreSQL before the 404.
10. While Redis is down a publish still succeeds, and reads are answered from memory.

## Decisions (from the review, 2026-12-25)

11. A change may take up to 30 seconds to reach apps in real life, and a deleted client key may keep
    working that long on the other servers. The tests hold both to 5 seconds, to leave some room.
12. Empty rollouts and off flags' default values leave the JSON, though that saves nothing after gzip.

The plan's other answers to the open points stand.

## Left open by the tickets

- **a.** Whether decision 5, saved groups on their own URL, belongs here or in its own ticket.
- **b.** Whether any app already uses the SDK.
- **c.** Whether browsers should get a group's IDs at all. Anyone with a client key can read them.
- **d.** Whether up to about a second is fine, both for a change to reach every copy and for a deleted
  client key to keep working. CQR-230 decided that a deleted key stops at once. Now decision 11.
- **e.** Whether to tell the other copies by message, or leave it to the check once a second.
- **f.** Whether a publish waits for the build.
- **g.** How long a payload stays, in memory and in Redis.

## Acceptance criteria

CQR-284:

- [ ] A client that accepts gzip gets gzip, and any other client gets the same JSON as before
- [ ] The payload is compressed once per build, not once per read
- [ ] The gzip response, the plain one and the stream's event carry the same ETag, and
      `If-None-Match` still gets a 304
- [ ] An SDK from before this work still evaluates every flag as it did
- [ ] `evaluation-cases.json` gives the same results in Rust and TypeScript
- [ ] The load generator asks for gzip. `node tests/load/run.mjs --only payloads,publish-storm` runs
      before and after, with Gbit/s, CPU and memory in the issue

CQR-285:

- [ ] A read whose key and payload are in memory makes no call to PostgreSQL or Redis
- [ ] With two copies of the app, every listening client ends on the new flags, whichever copies it
      talks to
- [ ] Two publishes at once always end with the newer payload in Redis and in every copy
- [ ] Each change that `bump()` covers shows up in every copy within 5 seconds
- [ ] Reads keep working while PostgreSQL is stopped, and while Redis is stopped
- [ ] Last-used times and hourly request counts stay right
- [ ] `node tests/load/run.mjs --only payloads,breaking-point,streams,publish-storm,outage` runs
      before and after, with the results in the issue

Both:

- [ ] `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check` and the SDK's tests pass
