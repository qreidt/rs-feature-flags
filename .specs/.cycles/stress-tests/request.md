# Request: Test how the app behaves under stress

|                  |                                                                                          |
|------------------|------------------------------------------------------------------------------------------|
| **Source**       | No Linear issue for the tests. Asked for on 2026-12-24. The bugs they confirm get one issue. |
| **Branch**       | `feat/stress-tests`, cut from `main` at `388695e`.                                       |
| **User framing** | "I want you to generate workload/concurrency tests cases for us to validate how it behaves in an production environment under stress." |
| **Type**         | Tests and tooling. No change to what the app does.                                       |
| **Size**         | Large. Two parts, six tasks.                                                             |
| **Blocked by**   | Nothing.                                                                                 |
| **Blocks**       | Nothing.                                                                                 |
| **Refined**      | One round of three questions, folded in below.                                           |

> This file records the brief **as received**.

## Goal

Know what the app does when many requests arrive at once, before production finds out. The 536
tests of `cargo test` each run in one uncommitted transaction on one connection, so no two
requests in them can race, and nothing measures speed.

## Decisions

- Confirmed bugs go to Linear: "Create a task in linear for them". This cycle fixes none.
- The load is the Large profile: 5,000 payload requests/s, 500 evaluations/s, 5,000 open streams
  and 1,000 flags.
- The target is a "local release build running with a set amount of resources", in Podman with
  `--cpus` and `--memory`.

## Acceptance criteria

- [ ] Concurrency tests in `cargo test` check that requests at the same moment leave correct data
- [ ] A test that exposes a bug stays in the file, ignored, with the number of its Linear issue
- [ ] One command builds the release image, runs every load scenario under fixed limits, and says
      which passed
- [ ] The first Large results are recorded here as measured
