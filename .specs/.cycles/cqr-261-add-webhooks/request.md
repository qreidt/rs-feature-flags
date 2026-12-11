# Request: Add webhooks at /webhooks

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-261](https://linear.app/cqr/issue/CQR-261/add-webhooks-at-webhooks), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 3 of 4 for feature 11, Live updates. Created 2026-12-07. |
| **Branch**       | `feat/add-webhooks`, cut from `feat/sdk-subscribe-to-changes` at `cdec05f`, CQR-260's hand-off. The PR targets `feat/sdk-subscribe-to-changes`.  |
| **User framing** | "Start implementing each one of issues for this item. For each of them: create a cycle with plan.md and tasks.md, start implementing each task inside the cycle, commit after finishing each of them, create a PR pointing to the branch from the issue before it. If it's the first issue, just point to main." |
| **Type**         | Feature. A table and model, an admin-only resource with a sub-resource, four pages and a sidebar link.                                          |
| **Size**         | Medium. The ticket estimates 4 hours.                                                                                                            |
| **Blocked by**   | Nothing in code. It stacks on CQR-260, in review as PR #59, to keep one line of PRs.                                                             |
| **Blocks**       | [CQR-262](https://linear.app/cqr/issue/CQR-262), which delivers to these webhooks.                                                              |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/Waj1swNp7u96QSXPgCmMmX                |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

Admins register URLs that should hear about flag changes, such as a deploy bot or a cache
purge. Step 4 delivers to them.

## Decisions (from the ticket)

1. `webhooks`: `id`, `name` (at most 100 characters), `url`, `environment_id` (nullable
   for every environment, cascade on delete), `events` (`jsonb` list), `secret`
   (encrypted with the app key), `enabled` (boolean, default true) and timestamps.
2. Events: `flags.published`, when a published revision changes an environment, and
   `saved_group.updated`, when a group changes. Step 4 adds `ping` for its test button.
3. URLs must be `https`, except `http://localhost` and `http://127.0.0.1` for local work.
4. The signing secret is `whsec_` and 32 letters and digits, generated on create. Unlike
   an API key, the server needs it to sign each delivery, so it's encrypted rather than
   hashed. The webhook's page shows it with Copy, and "Rotate secret" replaces it.
5. `/webhooks` lists name, URL, environment and events, with an Enabled badge. Each
   webhook has a page with its secret (and, from step 4, its deliveries), an edit form
   and delete behind a dialog.
6. Admins only, through `WebhookPolicy`. Editors and viewers see no sidebar link.
7. Writes record `webhook.created`, `webhook.updated`, `webhook.deleted` and
   `webhook.secret_rotated` in the audit log, never the secret.
8. The handler is `webhooks`, with the seven resource actions, and
   `webhooks::secrets::update` for rotating.

Files from the ticket: `database/migrations/<timestamp>_create_webhooks_table.rs`,
`src/models/webhook.rs` and `src/models/mod.rs`, `src/http/handlers/webhooks.rs`,
`src/http/handlers/webhooks/secrets.rs` and `src/http/handlers/mod.rs`,
`src/routes/web.rs`, `resources/js/pages/Webhooks/Index.tsx`, `Create.tsx`, `Show.tsx`
and `Edit.tsx`, `resources/js/layouts/app-layout.tsx` and `tests/webhooks.rs`.

## Acceptance criteria

- [ ] Only admins reach `/webhooks`
- [ ] An `http` URL other than localhost, a malformed URL and an empty event list are
      field errors
- [ ] The secret is stored encrypted, shown on the webhook's page, and changes on Rotate
- [ ] Deleting an environment deletes its webhooks
- [ ] Each write records its audit event, without the secret
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark
- [ ] All seven gates pass
