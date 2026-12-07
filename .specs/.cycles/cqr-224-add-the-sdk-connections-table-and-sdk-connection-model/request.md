# Request: Add the sdk_connections table and SdkConnection model

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-224](https://linear.app/cqr/issue/CQR-224/add-the-sdk-connections-table-and-sdkconnection-model), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 1 of 7 for feature 5, SDK connections. Created 2026-12-05. |
| **Branch**       | `feat/add-the-sdk-connections-table-and-sdk-connection-model`, cut from `feat/change-a-rollouts-percentage-from-the-flag-page` at `894a27a`. The PR targets that branch, stacked on #21. |
| **User framing** | "Start implementing each one of them. For each of them: 1. Create a cycle with plan.md and tasks.md 2. Start implementing each task inside the cycle. remember to commit after finishing after each of them 3. Create a PR pointing to the branch from the issue before it." Feature 5 starts once CQR-223 is done, stacked on its branch. |
| **Type**         | Feature. A migration, a model with a hook, and a relationship. No UI and no endpoint.                                                            |
| **Size**         | Small. The ticket estimates 2 hours.                                                                                                             |
| **Blocked by**   | Nothing in feature 5. It stacks on feature 4's last branch, in review as PR #21, so the stack stays one line.                                   |
| **Blocks**       | [CQR-225](https://linear.app/cqr/issue/CQR-225/list-and-create-sdk-connections-at-sdk-connections).                                             |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page shows the model: https://claude.ai/artifact/X6zdPpjZAoaXRpZF5jkCaq |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

An app that wants an environment's flags has nothing to identify itself with. There's no
record of which apps read which environment, and no key to put in their code.

## Requested change

From the ticket:

- Migration `create_sdk_connections_table`: `id`, `name` (string), `environment_id`
  (`foreign_id(...).constrained().cascade_on_delete()`), `client_key` (string, unique),
  timestamps.
- `src/models/sdk_connection.rs`: the `SdkConnection` model with `#[belongs_to]
  environment`, the `creating` hook, and `SdkConnectionFactory`: a fake app name in a
  new environment.
- `Environment` gets `#[has_many] sdk_connections`.
- Follow `models.md` (hooks) and `model-relationships.md`.

## Decisions (from the ticket)

1. The model is `SdkConnection` in an `sdk_connections` table.
2. A connection belongs to one environment. Several connections can share one, such as
   a web app and a mobile app on `production`.
3. The client key is `sdk-` followed by 16 letters and digits from
   `laravel::str::random(16)`. A `creating` hook sets it, so every way of creating a
   connection gets one, factories and the seeder included.
4. The key is public: it ships inside app code. It's stored as plain text, with a
   unique index. Secret keys belong to feature 6.
5. The key and the environment never change after creation. There's no rotation in v1:
   delete the connection and create a new one.
6. The name is required, at most 64 characters, and doesn't have to be unique.
7. Deleting the environment deletes its connections, through `cascade_on_delete`.

## Acceptance criteria

- [ ] `laravel migrate` creates `sdk_connections` with the foreign key and the unique
      index on `client_key`
- [ ] A new connection gets a key matching `\Asdk-[A-Za-z0-9]{16}\z`
- [ ] Two connections never get the same key
- [ ] An environment's `sdk_connections` load through the relationship
- [ ] Deleting the environment deletes its connections
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
