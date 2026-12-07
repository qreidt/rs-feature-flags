# Request: Add the api_keys table and ApiKey model

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-227](https://linear.app/cqr/issue/CQR-227/add-the-api-keys-table-and-apikey-model), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 1 of 3 for feature 6, Server-side evaluation API. Created 2026-12-05. |
| **Branch**       | `feat/add-the-api-keys-table-and-api-key-model`, cut from `feat/load-flags-in-the-sdk-client` at `366ece0`. The PR targets that branch, stacked on #28. |
| **User framing** | "Start monitoring the issue CQR-223: Load flags in the SDK client PR every 30 mins. After its done, start implementing targeting its branch. Start implementing each one of them. For each of them: 1. Create a cycle with plan.md and tasks.md 2. Start implementing each task inside the cycle. remember to commit after finishing after each of them 3. Create a PR pointing to the branch from the issue before it." The ticket named "Load flags in the SDK client" is CQR-233, feature 5's last, so feature 6 stacks on its branch. |
| **Type**         | Feature. A migration, a model with two methods, and a relationship. No UI and no endpoint.                                                       |
| **Size**         | Small. The ticket estimates 2 hours.                                                                                                             |
| **Blocked by**   | Nothing in feature 6. It stacks on feature 5's last branch, in review as PR #28, so the stack stays one line.                                   |
| **Blocks**       | [CQR-228](https://linear.app/cqr/issue/CQR-228/list-create-and-delete-api-keys-at-api-keys).                                                     |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page shows the model: https://claude.ai/artifact/LWvGkaUHB8PxsC1EMkZVkZ |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

A backend that wants flag values has to evaluate them itself, with an SDK. There's no
credential a server can hold to ask this app for the values instead. A public client key
won't do: it ships in browser code, and anyone can read it.

## Requested change

From the ticket:

- A migration for `api_keys`: `id`, `environment_id` (foreign key, cascade on delete),
  `name` (100 characters), `prefix` (8 characters), `secret_hash` (64 characters,
  unique) and timestamps.
- The `ApiKey` model, with its `belongs_to` environment, `issue`, `find_by_secret` and a
  factory.
- Files: the migration, `src/models/api_key.rs`, `src/models/mod.rs`, `Cargo.toml`,
  `tests/api_keys.rs`.

## Decisions (from the ticket)

1. A key belongs to one environment. A backend that reads staging and production uses
   two keys. Feature 16's management API needs keys that span environments, and adds
   them then.
2. The secret is `sk_` plus 40 letters and digits from `laravel::str::random`, 43
   characters in all.
3. The table stores the SHA-256 hash of the secret in hex, never the secret, as the
   framework's stateless-auth guide recommends. A database leak exposes no live key.
4. It also stores the secret's first 8 characters, such as `sk_Ab3dE`, so the list in
   step 2 can tell keys apart.
5. `ApiKey::issue(&environment, name)` creates the row and returns the key with its
   secret. That's the only time the server holds the secret.
6. `ApiKey::find_by_secret(secret)` hashes the secret and looks it up.
7. Deleting a key revokes it. Deleting an environment deletes its keys, by `cascade`.
8. `secret_hash` never serializes, so it can't reach a page or a JSON response.
9. Adds the `sha2` and `hex` crates, as the guide does.

## Acceptance criteria

- [ ] `issue` returns a 43-character secret starting with `sk_`, and the row holds its
      hash and first 8 characters, not the secret
- [ ] `find_by_secret` finds the key for its secret, and returns `None` for any other
      text
- [ ] Deleting the environment deletes its keys
- [ ] The model's JSON has no `secret_hash`
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
