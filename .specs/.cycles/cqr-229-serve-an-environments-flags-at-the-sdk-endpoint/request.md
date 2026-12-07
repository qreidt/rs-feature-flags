# Request: Serve an environment's flags at GET /api/sdk/{client_key}

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-229](https://linear.app/cqr/issue/CQR-229/serve-an-environments-flags-at-get-apisdkclient-key), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 4 of 7 for feature 5, SDK connections. Created 2026-12-05. |
| **Branch**       | `feat/serve-an-environments-flags-at-get-api-sdk-client-key`, cut from `feat/show-rename-and-delete-an-sdk-connection` at `228f0cd`. The PR targets that branch, stacked on #24. |
| **User framing** | "Start implementing each one of them. For each of them: 1. Create a cycle with plan.md and tasks.md 2. Start implementing each task inside the cycle. remember to commit after finishing after each of them 3. Create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. A JSON endpoint, a shared loader moved out of a handler, a payload type and a fixture.                                                  |
| **Size**         | Medium. The ticket estimates 3 hours.                                                                                                            |
| **Blocked by**   | [CQR-226](https://linear.app/cqr/issue/CQR-226/show-rename-and-delete-an-sdk-connection), in review as PR #24, and [CQR-221](https://linear.app/cqr/issue/CQR-221/bucket-users-into-rollouts-during-evaluation), in review as PR #19. Both are below this branch in the stack, so `definition` already has `key` and `rollout`. |
| **Blocks**       | [CQR-230](https://linear.app/cqr/issue/CQR-230/cache-the-sdk-payload-until-a-flag-changes), and feature 6's [CQR-232](https://linear.app/cqr/issue/CQR-232/evaluate-every-flag-at-post-apievaluations) reuses `for_environment`. |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page shows the payload: https://claude.ai/artifact/X6zdPpjZAoaXRpZF5jkCaq |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

A connection has a key, but nothing answers it. An app can't fetch its environment's
flags.

## Requested change

From the ticket:

- `src/actions/flag_definitions.rs`, with `src/actions/mod.rs` declared in
  `src/lib.rs`.
- Handler module `src/http/handlers/sdk_payloads.rs` with `show`.
- The route and its `CacheHeaders` in `src/routes/api.rs`.

## Decisions (from the ticket)

1. The route is `GET /api/sdk/{sdk_connection:client_key}` in `src/routes/api.rs`.
   Route model binding finds the connection by key, so an unknown key is a 404 before
   the handler runs.
2. The payload is `{"environment": "production", "features": {"checkout-redesign":
   {...}}}`. Each entry of `features` is the `FlagDefinition` that `evaluate` takes
   (CQR-214), with the `key` and `rollout` fields CQR-221 adds. The SDK hands it
   straight to its port, and any later rule field reaches the payload with no change
   here.
3. `features` is a `BTreeMap`, so flags come sorted by key, and the same data always
   gives the same body and the same ETag.
4. Every flag is listed. A flag that's off in the environment, or has no
   `flag_environments` row there, is `enabled: false` with an empty `rules` list. Its
   rules don't leak, and the SDK can still tell "off" from "unknown".
5. The private `definition` helper in `flags/evaluations.rs` moves to
   `src/actions/flag_definitions.rs`, beside a new `for_environment(&Environment)` that
   loads every flag with its row and rules in position order, in a fixed number of
   queries. "Test attributes" keeps using `definition`, and feature 6 will use
   `for_environment`.
6. `Payload` (`environment` and `features`) lives in `src/evaluation.rs`, next to
   `FlagDefinition`: it's the contract the SDK reads.
7. `CacheHeaders::new().public().max_age(30.seconds()).etag()` on the route. Browsers
   and CDNs reuse a payload for up to 30 seconds, and an unchanged payload comes back
   as `304 Not Modified`. Pushing changes to apps is feature 11.
8. CORS already allows any origin on `api/*`, so browser apps can fetch it.
9. The connection page from step 3 gets an "Endpoint" row: the full URL, with the copy
   button.
10. `tests/fixtures/sdk-payload.json` is an example payload: every operator, a rollout,
    an off flag and each value type. It deserializes into `Payload` and serializes back
    unchanged. Step 7's SDK tests serve it as the API's response, so both sides agree
    on the shape.

## Acceptance criteria

- [ ] A known key returns 200 with every flag of its environment, sorted by key
- [ ] Rules come in position order, with the same ids, conditions, values and rollouts
      as the database
- [ ] A flag that's off, or has no row in the environment, has `enabled: false` and no
      rules
- [ ] Rules from other environments never appear
- [ ] An unknown key returns 404
- [ ] The response has `Cache-Control: public, max-age=30` and an ETag, and a matching
      `If-None-Match` gets a 304
- [ ] `sdk-payload.json` round-trips through `Payload` unchanged
- [ ] The connection page shows the endpoint URL
- [ ] The "Test attributes" tests pass unchanged
- [ ] `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`,
      `npm run types:check`, `npm run check` and `npm test` pass
