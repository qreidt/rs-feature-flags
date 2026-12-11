# Tasks: Deliver webhooks with signatures and retries

CQR-262. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/deliver-webhooks`, cut from `feat/add-webhooks`. One commit per task, with
its checkbox update in the same commit.

- [x] **1. Add the deliveries table and the signature**
  - Move CQR-262 to In Progress in Linear when this task starts.
  - Write the signature example test and a delivery model test, and see them fail.
  - Build approach 1: the migration, `WebhookDelivery` and its factory, `deliveries` on
    `Webhook`, `sign`, and the `hmac` and `base64` dependencies.
  - Done when: the new tests, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-262): add the webhook deliveries table and signature`.
  - Result, 2026-12-11: CQR-262 moved to In Progress. Three tests in
    `tests/webhook_deliveries.rs` failed first, to compile, then passed: the Standard
    Webhooks example signature, every new secret decoding as a key, and a webhook's
    deliveries cascading on its delete. Built per approach 1. As-built: `sign` is
    `Webhook::signature`; the factory takes `Webhook::factory()` for its parent, as
    `SdkConnection`'s does; the lockfile only gains the two names, no new versions.
    `clippy` and `fmt` clean.
- [x] **2. Deliver a webhook with retries**
  - Write the job tests from approach 6, and see them fail.
  - Build approach 2: `src/jobs/`, `DeliverWebhook` and its retry schedule.
  - Done when: the new tests, `clippy` and `fmt` pass.
  - Commit: `feat(CQR-262): deliver signed webhooks with retries`.
  - Result, 2026-12-11: five job tests failed first, to compile with no `app::jobs`,
    then passed: a 204 posting the body as sent with the three headers, the signature
    verifying, and attempt 1 recorded; a 500 released after 1 minute, 5 minutes, 30
    minutes and 2 hours on attempts 1 to 4 and failed on 5, with five rows; a failed
    connection recording its error and released; a secret rotated after the dispatch
    signing the attempt, since `app.job` reloads the model as a worker does; and a
    disabled webhook's job deleted with nothing sent, while a ping to it goes. Built
    per approach 2, the schedule as `retry_after(attempt)`. Not covered by a test: the
    timeout's own wording, since the fake fails a connection but can't time one out.
    `clippy` and `fmt` clean.
- [x] **3. Send published flags and group changes**
  - Write the publish and saved group tests, and see them fail.
  - Build approaches 3 and 4 for `flags.published` and `saved_group.updated`:
    `src/actions/webhooks.rs`, `by_environment` and `Review::reaching`, and the
    dispatches in publications and saved groups.
  - Done when: `cargo test`, `clippy` and `fmt` pass.
  - Commit: `feat(CQR-262): send published flags and group changes to webhooks`.
  - Result, 2026-12-11: two tests failed first, with nothing queued, then passed: a
    draft switching on staging and production with a new default value queues
    nothing until it's published, then one event per environment to the webhook for
    every environment and staging's own to the staging webhook, with the body's flag,
    revision, summary and changes, a shared `id` per environment, and nothing to a
    disabled webhook, development's or one hearing only groups; and creating, editing
    and deleting a group queuing `saved_group.updated` with `change` to a staging
    webhook hearing groups, an edit changing nothing queuing nothing, and no body
    carrying the IDs. Built per approaches 3 and 4. As-built: the bodies come from
    `src/actions/webhooks.rs`'s `published`, `group_changed` and `ping`, sharing
    `send`; `occurred_at` is the timestamp's RFC 3339 text. `cargo test` 496,
    `clippy` and `fmt` clean.
- [x] **4. Send a test and list deliveries on the webhook page**
  - Write the Send test and page tests, and see them fail.
  - Build the ping, `webhooks/pings.rs` and its route, `deliveries` on `show`, and
    approach 5 on `Webhooks/Show`.
  - Check end to end and in the built-in browser, per "Checks beyond the tests".
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-262): send a test and list deliveries on the webhook page`.
  - Result, 2026-12-11: two tests failed first, a 404 for the pings route and no
    `deliveries` prop, then passed: Send test queues one `ping` naming the webhook,
    even a disabled one, for an admin only (a guest goes to login, an editor and a
    viewer get 403), and lands on the page with its event id flashed; and the page
    lists the webhook's newest 20 deliveries by id, a failed one with no status and
    its error. As-built: the flash is `ping`, the event id, rather than a
    `ping_sent` flag, so a second test restarts the 10-second watch; `ping`
    returns the id. End to end on the dev server with its queue worker, after
    migrating the dev database: a local receiver on port 4000 got the ping, a staging
    publish of `checkout-redesign` and a 500'd ping's retry 62 seconds later with
    the same `webhook-id`, each signature checking out against the page's secret
    as a Standard Webhooks receiver checks it; the table filled in without a reload
    each time, and a webhook on a closed port showed No response with the
    connection error. Checked at 375 (the table scrolls inside itself, the page
    stays 375 wide) and 1280, light and dark. The two test webhooks were deleted
    after. Gates: `cargo test` 498, `clippy` and `fmt` clean, `types:check` and
    `check` pass, Vitest 337 for the repo, the build passes.
- [x] **5. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `features/admin-ui/README.md` and `.cycles/README.md`.
  - Commit: `docs(CQR-262): record the as-built webhook deliveries`.
  - Result, 2026-12-11: `architecture.md` gains an "Implemented (CQR-262)" block
    after CQR-261's, on the table, the signature, the job and its retries, the bodies
    and where they're queued, Send test and the page, and the `cargo test` row's 498
    with `tests/webhook_deliveries.rs`; `product.md` the publish and group
    deliveries in feature 11 and **delivery** in the glossary; `roadmap.md` the
    feature 11 paragraph and CQR-262 implemented; `.specs/README.md` the status and
    build line on `feat/deliver-webhooks`; `features/admin-ui/README.md` the Send
    test and Deliveries decision and its ticket row; `.cycles/README.md` this cycle.
- [x] **6. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/add-webhooks`, stacked on #60.
  - Move CQR-262 to In Review and link the PR.
  - Commit: `docs(CQR-262): hand off the cycle`.
  - Result, 2026-12-11: pushed `feat/deliver-webhooks` and opened
    [#61](https://github.com/qreidt/rs-feature-flags/pull/61) against
    `feat/add-webhooks`, stacked on #60. CQR-262 is In Review with the PR linked.
    This is the last of feature 11's four tickets.
