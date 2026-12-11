# Plan: Deliver webhooks with signatures and retries

CQR-262. Planned 2026-12-11. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium to large, about 6 hours. A table and model, a queued job with its own
retry schedule, the bodies of three events, dispatches from two existing writes, a
sub-resource, and a section on the webhook's page.

## What changes

| Area          | Today                                  | After this cycle                                                              |
|---------------|----------------------------------------|-------------------------------------------------------------------------------|
| Tables        | `webhooks`                             | Also `webhook_deliveries`, one row per attempt                                |
| Jobs          | None: `src/jobs/` doesn't exist        | `DeliverWebhook`, signed POSTs retried at 1 min, 5 min, 30 min and 2 h        |
| Writes        | Publish and group writes record audits | They also queue deliveries, after their transaction commits                   |
| Routes        | `/webhooks` and its secret             | Also `POST /webhooks/{webhook}/pings`, Send test                              |
| Webhook page  | Settings and the secret                | Also Send test and the last 20 deliveries                                     |
| Dependencies  | —                                      | `hmac` 0.13 and `base64` 0.22, both already in `Cargo.lock` through the framework |

## Approach

### 1. Deliveries table, model and signing

- Migration `create_webhook_deliveries_table`: `id`, `webhook_id` (constrained, cascade
  on delete), `event` (32), `event_id` (64), `attempt` (integer), `status_code` (nullable
  integer), `error` (nullable text), `duration_ms` (integer) and `created_at` alone, as
  `audit_events` has, since nothing updates a delivery. Indexed on `(webhook_id, id)` for
  the page's newest 20.
- `src/models/webhook_delivery.rs`: `WebhookDelivery` with `#[belongs_to] webhook`, and a
  factory for the page's tests. `Webhook` gets `#[has_many] deliveries`.
- Signing, in `src/models/webhook.rs`, so a test can check it against the spec:

  ```rust
  /// The Standard Webhooks signature of one delivery: `v1,` and the base64 HMAC-SHA256 of
  /// `{id}.{timestamp}.{body}`, keyed with the secret's base64 after `whsec_`.
  pub fn sign(secret: &str, id: &str, timestamp: i64, body: &str) -> String
  ```

  Standard Webhooks libraries take the key as the base64 after `whsec_`. Our 32 letters
  and digits are valid base64 for 24 bytes, so a receiver passing the secret as shown
  verifies the same key. The test uses the spec's own example: secret
  `whsec_MfKQ9r8GKYqrTwjUPD8ILPZIo2LaLaSw`, id `msg_p5jXN8AQM9LWM0D4loKWxJek`,
  timestamp `1614265330`, body `{"test": 2432232314}`, signature
  `v1,g0hM9SsE+OTPJTGt/tmIKtSyZlE3uFJELVlNIOLJ1OE=` (checked with Node's `crypto`
  while planning).

### 2. The job

`src/jobs/deliver_webhook.rs`, with `src/jobs/mod.rs` and `pub mod jobs;` in `lib.rs`:

```rust
#[derive(Queueable)]
pub struct DeliverWebhook {
    pub webhook: Webhook,
    pub event: String,
    pub event_id: String,
    /// The JSON exactly as signed and sent.
    pub body: String,
}

#[job(name = "webhooks.deliver", tries = 5, backoff = 1.minutes())]
impl DeliverWebhook {
    async fn handle(self, attempt: &Attempt) -> laravel::Result<()> { … }
}
```

- `webhook` is a model field, so the worker reloads it per attempt: a retry signs with
  the secret as it is then, so Rotate takes effect, and a deleted webhook's job is
  dropped by the framework.
- A webhook disabled since the dispatch gets nothing: `attempt.delete()`. A `ping` still
  goes, so an admin can test a webhook before enabling it.
- Each attempt signs with the current time, since receivers refuse old timestamps, and
  POSTs the body as `application/json` with `webhook-id`, `webhook-timestamp` and
  `webhook-signature`, under a 10-second timeout.
- It records a `WebhookDelivery`: the attempt number, the status code or the error
  ("Timed out after 10 seconds" for a timeout, the client's message otherwise), and the
  milliseconds taken.
- A 2xx returns `Ok`. Anything else releases the job itself, after 1 minute, 5 minutes,
  30 minutes or 2 hours by attempt number, so the schedule is the job's own and a test
  can assert it with `assert_released_after`. The fifth failure calls
  `attempt.fail(…)`, which lands in `failed_jobs`. Releases count toward `tries = 5`;
  `backoff` only spaces out an unexpected error, such as the database being down.

### 3. The events

`src/actions/webhooks.rs` builds the bodies and dispatches, so the handlers stay a line
each:

- `published(flag, revision, publisher, review, keys)`: one event per environment the
  publish reaches, to the enabled webhooks hearing `flags.published` there or everywhere.
- `group_changed(group, change)`, `change` being `created`, `updated` or `deleted`: one
  event to every enabled webhook hearing `saved_group.updated`, whatever its
  environment, since a group reaches every environment.
- `ping(webhook)`: one event to that webhook.
- Each event's `id` is `msg_` and 24 letters and digits, shared by the webhooks that get
  it and kept across retries, as Standard Webhooks expects. `occurred_at` is RFC 3339.

Bodies:

```json
{"id": "msg_…", "event": "flags.published", "occurred_at": "2026-12-11T19:30:00Z",
 "environment": {"key": "production"},
 "flag": {"key": "checkout-redesign", "value_type": "boolean"},
 "revision": {"number": 4, "comment": "Widen to 10%", "published_by": "Ana Souza",
              "summary": "production: 1 rule changed"},
 "changes": [{"kind": "rollout", "number": 2, "from": …, "to": …}]}

{"id": "msg_…", "event": "saved_group.updated", "occurred_at": "…",
 "saved_group": {"key": "beta-testers", "name": "Beta testers", "kind": "ids", "change": "updated"}}

{"id": "msg_…", "event": "ping", "occurred_at": "…", "webhook": {"name": "Deploy bot"}}
```

`changes` is the diff's `Change`s reaching that environment, without their
`environment_id`, and `summary` is `revisions::summarize` of them. To know which changes
reach which environment, `revisions` gains `by_environment(to, changes)`: each reached
environment with its own changes plus a new default value where `to` is on. `reached`
becomes its keys, and `Review` keeps the map as `reaching`.

`WebhookEvent::name()` gives the event's text for the job and the table.

### 4. Dispatch points

- `flags/revisions/publications.rs`: `webhooks::published(…)` inside the existing
  transaction, after `revisions::publish`. Inside a transaction the queue waits for the
  commit and drops the jobs on a rollback.
- `saved_groups.rs`: `store`, `update` when something changed (the same test as its
  audit event) and `destroy`, each inside its transaction.
- `webhooks/pings.rs`: `store` on `POST /webhooks/{webhook}/pings`, behind
  `WebhookPolicy::update`, queues the ping, flashes `ping_sent` and redirects to the
  page. It records no audit event, since it changes nothing.

### 5. The page

- `show` adds `deliveries`: the webhook's newest 20 by id.
- `Webhooks/Show`: "Send test" beside Edit; a Deliveries section with a table of event
  and its id, attempt, result (the status as a green or red badge, or the error), time
  taken and when; empty, "No deliveries yet. Send test to try this webhook." After Send
  test, a notice, and `usePoll` reloads `deliveries` every 2 seconds for 10 seconds, so
  the test's row appears once the worker sends it.
- Types: `WebhookDelivery`, and `ping_sent` in the flash.

### 6. Tests

`tests/webhook_deliveries.rs`:

- The spec's signature example, with no database.
- The job, through `app.job(…)` and `client::fake()`: a 200 sends the body with the
  three headers, the signature verifying with `sign`, and records attempt 1 with its
  status; a 500 on attempts 1 to 4 releases after 1 minute, 5 minutes, 30 minutes and
  2 hours, and on attempt 5 fails; a failed connection records its error and releases;
  a secret rotated after the dispatch signs the attempt; a disabled webhook is
  deleted with nothing sent, and a ping to it still goes.
- Publishing, with `queue::fake()`: a draft changing production and staging reaches the
  webhook for every environment twice and each environment's own once, with the
  bodies above, and none of the disabled one, another environment's, or one hearing
  only groups.
- Saved groups: creating, updating and deleting queue `saved_group.updated` with
  `change`, an update changing nothing queues nothing, and no body carries the IDs.
- Send test: an admin's post queues a ping and lands on the page with `ping_sent`;
  editors and viewers get 403; the page lists the newest 20 deliveries.

## Checks beyond the tests

- End to end against `npm run dev`, whose queue worker runs the jobs: a small Node
  receiver in the scratchpad on `http://localhost:4000` verifies each signature the
  Standard Webhooks way and answers 200, or 500 when told to. Send test, a publish in
  development and a group edit each reach it signed; with it answering 500, the page
  lists the failed attempt and the job waits a minute for the next.
- The built-in browser as the seeded admin at 375 px and 1280 px, light and dark: Send
  test, its notice, the delivery appearing without a reload, and both a 200 and a 500
  row in the list.

## Risks

- **Releases and `tries`.** The docs say releases count toward `tries`. If a release on
  the fifth attempt didn't, the job could run a sixth time; the job fails itself on the
  fifth, so it doesn't release then.
- **The sync queue in tests.** Tests run dispatched jobs at once unless the queue is
  faked, so tests that publish without a fake would try to deliver. Only webhooks
  trigger deliveries, and existing tests create none.
