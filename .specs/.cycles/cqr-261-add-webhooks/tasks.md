# Tasks: Add webhooks at /webhooks

CQR-261. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/add-webhooks`, cut from `feat/sdk-subscribe-to-changes`. One commit per
task, with its checkbox update in the same commit.

- [x] **1. Add the webhooks table and Webhook model**
  - Move CQR-261 to In Progress in Linear when this task starts.
  - Write the factory, encrypted secret and environment cascade tests, per approach 6,
    and see them fail.
  - Build approach 1: the migration, `Webhook`, `WebhookEvent`, `WebhookPolicy` and the
    factory.
  - Done when: the new tests, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-261): add the webhooks table and webhook model`.
  - Result, 2026-12-11: CQR-261 moved to In Progress. Five tests in `tests/webhooks.rs`
    failed first, to compile, with no `Webhook`, then passed: the factory's enabled
    webhook with a `whsec_` secret for every environment, two new secrets differing,
    events saving and serializing by their names with no `secret` in the JSON, the
    column holding ciphertext that decrypts to the secret, and deleting an environment
    deleting its webhook while an all-environments one stays. Built per approach 1.
    `create!` takes the plain secret for the `Encrypted<String>` field, so the first
    planned risk didn't happen. As-built: the factory's URL is `fake.url()` and
    `/hooks/flags`. `clippy` and `fmt` clean.
- [x] **2. List, create and show webhooks**
  - Write the guest, role, list, create, bad input and page tests, `manage_webhooks` in
    `tests/roles.rs`, the audit link test and the `webhook.created` sentence, and see
    them fail.
  - Build approaches 2 to 5 for `index`, `create`, `store` and `show`: the input and
    `LocalOrHttps`, the routes, the audit entries, the shared ability, the sidebar link,
    `Webhooks/Index`, `Create` and `Show` without Rotate, and `webhook-form.tsx`.
  - Done when: the Rust tests, `npm test`, `npm run types:check` and `npm run check`
    pass.
  - Commit: `feat(CQR-261): list, create and show webhooks`.
  - Result, 2026-12-11: eight new tests in `tests/webhooks.rs`, `manage_webhooks` in
    `tests/roles.rs`, the admin-only link in `tests/audit_log.rs` and the
    `webhook.created` sentence failed first, then passed: guests sent to sign in, editors
    and viewers refused every route, the list by name with environments and events and
    no secret, the form's environments and events, creating with a new secret and its
    audit event without it, a form post with an unticked switch saving a disabled
    webhook for every environment, bad input, and the page's `secret` prop. Built per
    approaches 2 to 5 for these four actions. As-built: `WebhookEvent` derives `Enum`,
    which a validated field needs; `NewWebhook` has no `fills`, since `events` is a
    `Vec` and the column a `Json`; an unknown event reports under `events.0`; a guest's
    JSON post gets a 401, so the guest test posts a form; the sentence suite's fallback
    row moved from `webhook.created` to `experiment.created`; the sidebar's `adminOnly`
    became `can`, naming the ability. `cargo test` 481, `clippy`, `fmt`, `types:check`,
    `check` clean, `npm test` passing.
- [x] **3. Edit, delete and rotate a webhook's secret**
  - Write the update, rotate and delete tests and the other three sentences, and see
    them fail.
  - Build `edit`, `update`, `destroy` and `webhooks::secrets::update`, `Webhooks/Edit`
    with its delete dialog, and Rotate on the page.
  - Check in the built-in browser, per "Checks beyond the tests".
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-261): edit, delete and rotate a webhook's secret`.
  - Result, 2026-12-11: five new tests in `tests/webhooks.rs`, the four other routes
    added to the guest and role tests, and three sentences failed first, then passed:
    the edit form, updating with each changed field recorded and the secret kept, saving
    without changes recording nothing, rotating with a `{}` audit event and the
    `secret_rotated` flash on the page it lands on, and deleting. Built per approaches
    3 and 5. As-built: `EditWebhook` authorizes with `route("webhook")`; the audit
    names environments by key, read before and after with `environment_key`; the flash
    is asserted by following the redirect, as `tests/api_keys.rs` does. Browser check
    against `npm run dev`, after migrating the dev database: as admin at 1280 light,
    the empty list, an http URL refused with the https message, a localhost URL for
    development saved and shown with its secret, Rotate's dialog changing the secret
    with the notice, an edit to every environment and disabled, three linked sentences
    in the audit log; at 375 dark, the list, the page and the edit form readable, and
    the delete dialog emptying the list. As the editor, no Webhooks link and a 403 at
    `/webhooks`. The console had only the expected 403. All seven gates pass:
    `cargo test` 486, `npm test` 337 in the repo.
- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `features/admin-ui/README.md` and `.cycles/README.md`.
  - Commit: `docs(CQR-261): record the as-built webhooks`.
  - Result, 2026-12-11: `architecture.md` gains the CQR-261 block at the end of Data
    and `manage_webhooks` among the shared abilities, with the gate counts at 486 and
    337; `product.md` the feature 11 sentence and the Webhook glossary entry;
    `roadmap.md` the maturity sentence and CQR-261 as implemented; `.specs/README.md`
    the in-progress sentence and the build status on `feat/add-webhooks`;
    `features/admin-ui/README.md` the Webhooks decision, Users no longer the only
    admin-only page, and the tickets row; `.cycles/README.md` this cycle's entry.
- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/sdk-subscribe-to-changes`, stacked on
    #59.
  - Move CQR-261 to In Review and link the PR.
  - Commit: `docs(CQR-261): hand off the cycle`.
  - Result, 2026-12-11: pushed `feat/add-webhooks` and opened
    [#60](https://github.com/qreidt/rs-feature-flags/pull/60) against
    `feat/sdk-subscribe-to-changes`, stacked on #59. CQR-261 is In Review with the PR
    linked. CQR-262 branches from here.
