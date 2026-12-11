# Request: Deliver webhooks with signatures and retries

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-262](https://linear.app/cqr/issue/CQR-262/deliver-webhooks-with-signatures-and-retries), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 4 of 4 for feature 11, Live updates. Created 2026-12-07. |
| **Branch**       | `feat/deliver-webhooks`, cut from `feat/add-webhooks` at `9c8ee57`, CQR-261's hand-off. The PR targets `feat/add-webhooks`.                     |
| **User framing** | "Start implementing each one of issues for this item. For each of them: create a cycle with plan.md and tasks.md, start implementing each task inside the cycle, commit after finishing each of them, create a PR pointing to the branch from the issue before it. If it's the first issue, just point to main." |
| **Type**         | Feature. A queued job, a table and model, dispatches from two writes, a sub-resource and a section on the webhook's page.                       |
| **Size**         | Medium to large. The ticket estimates 6 hours.                                                                                                   |
| **Blocked by**   | Nothing in code. It stacks on CQR-261, in review as PR #60, whose webhooks it delivers to.                                                       |
| **Blocks**       | Nothing. It finishes feature 11.                                                                                                                 |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/Waj1swNp7u96QSXPgCmMmX                |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

When a flag is published or a group changes, every matching webhook gets a signed POST,
retried until it lands or five attempts fail, and admins can see each attempt.

## Decisions (from the ticket)

1. Publishing a revision (CQR-246) and saving or deleting a saved group dispatch one
   queued job per enabled webhook that wants the event and the environment. They
   dispatch after the transaction commits.
2. `flags.published` body: `{"id", "event", "occurred_at", "environment", "flag",
   "revision", "changes"}`, where `changes` is the `revisions::diff` summary for that
   environment. A publish that changes two environments sends one event per
   environment. `saved_group.updated` body: `{"id", "event", "occurred_at",
   "saved_group"}`. No body carries a secret or a group's ID list.
3. Headers follow the Standard Webhooks scheme, so receivers can use its libraries:
   `webhook-id`, `webhook-timestamp` and `webhook-signature: v1,<base64 HMAC-SHA256 of
   "{id}.{timestamp}.{body}">`, keyed with the webhook's secret.
4. A 2xx response within 10 seconds is a delivery. Anything else is retried after 1
   minute, 5 minutes, 30 minutes and 2 hours, and the job gives up after the fifth
   attempt.
5. `webhook_deliveries`: `id`, `webhook_id` (cascade on delete), `event`, `event_id`,
   `attempt`, `status_code` (nullable), `error` (nullable), `duration_ms` and
   `created_at`. The webhook's page lists the last 20, newest first. Pruning old rows is
   out of scope.
6. "Send test" on the webhook's page queues a `ping` event.
7. Tests fake the HTTP client and run the job directly, as the framework's HTTP client
   and queue guides do.

Files from the ticket: `database/migrations/<timestamp>_create_webhook_deliveries_table.rs`,
`src/models/webhook_delivery.rs`, `src/models/webhook.rs` and `src/models/mod.rs`,
`src/jobs/deliver_webhook.rs` and `src/jobs/mod.rs`,
`src/http/handlers/flags/revisions/publications.rs`, `src/http/handlers/saved_groups.rs`
and `src/http/handlers/webhooks/pings.rs`, `resources/js/pages/Webhooks/Show.tsx` and
`tests/webhook_deliveries.rs`.

## Acceptance criteria

- [ ] Publishing a change sends `flags.published` to each matching webhook, one event per
      changed environment, and none to disabled webhooks or other environments' webhooks
- [ ] Saving a group sends `saved_group.updated`
- [ ] The signature verifies with the webhook's secret, and changes after Rotate
- [ ] A 500 or a timeout is retried on the schedule above, then stops after five attempts
- [ ] Each attempt is listed on the webhook's page with its status or error
- [ ] Send test delivers a `ping`
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark
- [ ] All seven gates pass
