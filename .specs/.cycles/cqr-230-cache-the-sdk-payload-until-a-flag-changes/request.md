# Request: Cache the SDK payload until a flag changes

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-230](https://linear.app/cqr/issue/CQR-230/cache-the-sdk-payload-until-a-flag-changes), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 5 of 7 for feature 5, SDK connections. Created 2026-12-05. |
| **Branch**       | `feat/cache-the-sdk-payload-until-a-flag-changes`, cut from `feat/serve-an-environments-flags-at-get-api-sdk-client-key` at `d574784`. The PR targets that branch, stacked on #25. |
| **User framing** | "Start implementing each one of them. For each of them: 1. Create a cycle with plan.md and tasks.md 2. Start implementing each task inside the cycle. remember to commit after finishing after each of them 3. Create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. A server-side cache in front of the CQR-229 endpoint, and listeners that invalidate it.                                                 |
| **Size**         | Small. The ticket estimates 2 hours.                                                                                                             |
| **Blocked by**   | [CQR-229](https://linear.app/cqr/issue/CQR-229/serve-an-environments-flags-at-get-apisdkclient-key), in review as PR #25, below this branch in the stack. |
| **Blocks**       | Nothing in feature 5. CQR-231 and CQR-233 read the payload's shape, which this cycle doesn't change.                                             |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page covers the cache: https://claude.ai/artifact/X6zdPpjZAoaXRpZF5jkCaq |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

Every request to `GET /api/sdk/{client_key}` loads every flag, row and rule of the
environment again. Apps poll it, so reads far outnumber writes.

## Requested change

From the ticket:

- `src/http/handlers/sdk_payloads.rs`: build the payload through `cache::remember`.
- `src/listeners/sdk_payloads.rs`: the listeners and the counter key.

## Decisions (from the ticket)

1. `cache::remember` with the key `sdk:payload:{environment_id}:{version}`, for one
   hour. The cache stores the `Payload` as JSON, never models.
2. `version` is one counter, `sdk:payload:version`. A missing counter reads as `0`.
   Every write that can change a payload bumps it with `cache::increment_or_add`, with
   a 30-day lifetime. Every environment rebuilds on its next request, and the old
   entries expire on their own. Writes are rare next to reads, so one counter beats
   working out which environment each write touched.
3. A versioned key, not `cache::forget`: a request that read the old data before a
   write stores it under the old version, which nobody reads again. With `forget`,
   that late write would put a stale payload back for an hour.
4. Payloads live an hour and the counter 30 days, so when the counter expires and
   restarts, every key it reuses expired long ago.
5. Listeners in `src/listeners/sdk_payloads.rs` on `Created`, `Updated` and `Deleted`
   of `Flag`, `Environment`, `FlagEnvironment` and `TargetingRule` bump the counter.
   Cascade deletes fire no events for the child rows, but the parent's `Deleted`
   covers them. Feature 4's rollout columns live on `TargetingRule`, so its writes are
   covered too.
6. Model event listeners wait for the transaction to commit (`models.md`, Events), so
   the reorder's two updates in one transaction (CQR-218) bump only after both land.
7. `SdkConnection` writes don't bump it: nothing about connections is in the payload.
8. Finding the connection by key stays a database query. It's one indexed read, and a
   deleted connection must stop working at once.

## Acceptance criteria

- [ ] A second request is served from the cache: a write made with `quietly()` between
      the two doesn't show up
- [ ] Turning a flag on or off, editing it and deleting it each show up on the next
      request
- [ ] Adding, editing, moving and deleting a rule each show up on the next request
- [ ] Editing or deleting an environment shows up on the next request
- [ ] Creating, renaming or deleting an SDK connection leaves the counter alone
- [ ] A deleted connection's key returns 404 on the very next request
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
