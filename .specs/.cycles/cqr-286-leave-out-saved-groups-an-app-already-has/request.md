# Request: Leave out saved groups an app already has

|                  |                                                                                          |
|------------------|------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-286](https://linear.app/cqr/issue/CQR-286), team `CQR`, project "rs-feature-flags". |
| **Branch**       | `feat/leave-out-saved-groups-an-app-already-has`, cut from `main` at `bb97680`.          |
| **User framing** | "fix the CQR-286 line in architecture.md. Start a new cycle in a new branch for it. commit the plan and tasks markdown files. Start implementing one task at a time. When finishing each task, remember to commit it. Open the PR remembering to include the results achieved when done" |
| **Type**         | Performance.                                                                             |
| **Size**         | Medium.                                                                                  |
| **Blocked by**   | Nothing. CQR-284 and CQR-285, which this builds on, are merged as PR #87.                |
| **Blocks**       | Nothing.                                                                                 |
| **Refined**      | One round, before the cycle, on 2026-12-25. The user picked one request over a URL for the groups. |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

After a change to a flag, an app that already has the saved groups downloads the flags and not the
groups' IDs.

The compressed payload of the `load` seeder, with 1,000 flags and one group of 10,000 IDs:

| | Whole payload | Without the group's IDs |
|---|---|---|
| IDs like `user-1` | 43 KB | 20 KB |
| UUIDs | 224 KB | 20 KB |

With UUIDs, one publish sends 5,000 listening apps about 1.1 GB. It would be about 100 MB.

## Decisions (from the ticket)

1. The payload names the version of its groups, a hash of the groups that the environment's live rules
   use. SDKs up to 0.3.1 ignore the new field.
2. The server builds two copies of each payload, with and without the groups. Both are compressed and
   answered from memory. They come from one build and carry one ETag, the one the stream announces.
3. The server sends the copy without groups only when `groups` in the query names the current version.
   In every other case it sends the full one.
4. The SDK sends the version it has. When the answer has no groups, it keeps its own. When it does, it
   replaces the flags and the groups together.
5. The SDK still works with a server that doesn't know `groups`.
6. The groups get no URL of their own. An app would need two trips, one after the other, and the SDK
   would have to hold new flags back until the groups arrive.

## Left open by the ticket

- **a.** Whether browsers should get the IDs at all. Anyone with a client key can read every ID in a
  group that a live rule uses.

## Acceptance criteria

- [ ] After a change to a flag, an app that has the groups downloads the flags and not the groups
- [ ] After a change to a group, an app gets the new flags and the new groups in one request
- [ ] A first load takes one request
- [ ] An app never uses new flags with old groups. When a download fails, it keeps the flags and
      groups it had
- [ ] SDK 0.3.1 and older still evaluate every flag as they did
- [ ] The new SDK works with a server that doesn't know `groups`
- [ ] `tests/fixtures/evaluation-cases.json` gives the same results in Rust and TypeScript
- [ ] `node tests/load/run.mjs --only payloads,publish-storm` runs before and after, with the results
      in the issue
- [ ] `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check` and the SDK's tests pass
