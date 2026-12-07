# Request: List and create SDK connections at /sdk-connections

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-225](https://linear.app/cqr/issue/CQR-225/list-and-create-sdk-connections-at-sdk-connections), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 2 of 7 for feature 5, SDK connections. Created 2026-12-05. |
| **Branch**       | `feat/list-and-create-sdk-connections`, cut from `feat/add-the-sdk-connections-table-and-sdk-connection-model` at `8e55665`. The PR targets that branch, stacked on #22. |
| **User framing** | "Start implementing each one of them. For each of them: 1. Create a cycle with plan.md and tasks.md 2. Start implementing each task inside the cycle. remember to commit after finishing after each of them 3. Create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. A resource handler, two Inertia pages, a shared copy button and a seeded connection.                                                    |
| **Size**         | Medium. The ticket estimates 3 hours.                                                                                                            |
| **Blocked by**   | [CQR-224](https://linear.app/cqr/issue/CQR-224/add-the-sdk-connections-table-and-sdkconnection-model), in review as PR #22. This branch builds on it. |
| **Blocks**       | [CQR-226](https://linear.app/cqr/issue/CQR-226/show-rename-and-delete-an-sdk-connection).                                                        |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page mocks the list and the form: https://claude.ai/artifact/X6zdPpjZAoaXRpZF5jkCaq |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

Connections exist in the database since CQR-224, but no admin can see or make one. The
sidebar's "SDK connections" link has led to a 404 since CQR-200.

## Requested change

From the ticket:

- Routes in `src/routes/web.rs`: `GET /sdk-connections`, `GET /sdk-connections/create`
  and `POST /sdk-connections`.
- Pages `resources/js/pages/SdkConnections/Index.tsx` and `Create.tsx`, with
  `AppLayout`.
- `resources/js/components/copy-button.tsx`.
- `SdkConnection`, with its environment, in `resources/js/types/index.ts`.

## Decisions (from the ticket)

1. Handler module `src/http/handlers/sdk_connections.rs` with `index`, `create` and
   `store`, following `environments.rs`.
2. The list is a Catalyst table, like the environments list: name, the environment's
   key as a badge, the client key in monospace with a copy button, and the created
   date. Oldest first, by `id`, with no pagination: connections are few.
3. With no connections, an empty state says what a connection is and links to "Create
   connection".
4. The form at `/sdk-connections/create` asks for a name and an environment, from a
   select of every environment. The key is generated, never typed.
5. `store` validates the name (required, at most 64 characters) and the environment
   (required, exists), saves, and redirects to the list. Step 3 changes the redirect to
   the new connection's page.
6. The copy button is a small shared component: `navigator.clipboard.writeText`, then
   "Copied" for two seconds. Steps 3 and 4 reuse it.
7. The seeder adds an "Example web app" connection on `development`, only when the
   environments seeder ran, like the example rule.
8. Every route sits behind `Authenticate`.

## Acceptance criteria

- [ ] Guests are redirected to `/login`
- [ ] The list shows each connection's name, environment, key and created date
- [ ] Creating a connection saves it with a generated key, and it appears in the list
- [ ] A missing name, a name over 64 characters or an unknown environment shows a field
      error
- [ ] The copy button puts the key on the clipboard
- [ ] The sidebar marks "SDK connections" as current on these pages
- [ ] `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`,
      `npm run types:check`, `npm run check` and `npm test` pass
