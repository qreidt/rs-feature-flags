# Request: Show, rename and delete an SDK connection

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-226](https://linear.app/cqr/issue/CQR-226/show-rename-and-delete-an-sdk-connection), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 3 of 7 for feature 5, SDK connections. Created 2026-12-05. |
| **Branch**       | `feat/show-rename-and-delete-an-sdk-connection`, cut from `feat/list-and-create-sdk-connections` at `60677c9`. The PR targets that branch, stacked on #23. |
| **User framing** | "Start implementing each one of them. For each of them: 1. Create a cycle with plan.md and tasks.md 2. Start implementing each task inside the cycle. remember to commit after finishing after each of them 3. Create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. Four more resource actions and two Inertia pages.                                                                                       |
| **Size**         | Medium. The ticket estimates 3 hours.                                                                                                            |
| **Blocked by**   | [CQR-225](https://linear.app/cqr/issue/CQR-225/list-and-create-sdk-connections-at-sdk-connections), in review as PR #23. This branch builds on it. |
| **Blocks**       | [CQR-229](https://linear.app/cqr/issue/CQR-229/serve-an-environments-flags-at-get-apisdkclient-key).                                            |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page mocks the connection page and the edit form: https://claude.ai/artifact/X6zdPpjZAoaXRpZF5jkCaq |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

A connection can be listed and created, but not opened, renamed or removed. An app that
is retired keeps a working key forever.

## Requested change

From the ticket:

- Routes in `src/routes/web.rs`: `GET /sdk-connections/{sdk_connection}`,
  `GET /sdk-connections/{sdk_connection}/edit`, `PUT /sdk-connections/{sdk_connection}`
  and `DELETE /sdk-connections/{sdk_connection}`.
- Pages `resources/js/pages/SdkConnections/Show.tsx` and `Edit.tsx`, with a back link
  to the list.

## Decisions (from the ticket)

1. `show` at `/sdk-connections/{sdk_connection}`, bound by `id`, so an unknown id is a
   404. List rows link to it, and `store` now redirects here.
2. The page is a Catalyst description list: name, environment, client key with the
   copy button from step 2, and created date.
3. Under the key, a note: "This key is public. It goes into your app's code, and anyone
   who has it can read this environment's flags and rules. Keep secrets out of rule
   conditions."
4. `edit` at `/sdk-connections/{sdk_connection}/edit` changes the name only. The
   environment and the key show as read-only text, since neither changes after creation
   (step 1).
5. "Delete" sits on the edit page and opens a Catalyst `Dialog` first, like
   `Environments/Edit.tsx`. The dialog says apps using this key stop getting flags.
   After the delete, the list.
6. Handlers `show`, `edit`, `update` and `destroy` join `sdk_connections.rs`. The
   update input has only `name`, so an `environment_id` or `client_key` in the request
   is ignored.

## Acceptance criteria

- [ ] An unknown id is a 404
- [ ] Creating a connection lands on its page
- [ ] The page shows the key with a working copy button and the public-key note
- [ ] Renaming saves the new name and leaves the key and environment unchanged
- [ ] An `environment_id` or `client_key` sent with the update changes nothing
- [ ] Deleting asks first, then removes the connection and returns to the list
- [ ] `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`,
      `npm run types:check`, `npm run check` and `npm test` pass
