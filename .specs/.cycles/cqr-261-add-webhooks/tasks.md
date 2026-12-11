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
- [ ] **2. List, create and show webhooks**
  - Write the guest, role, list, create, bad input and page tests, `manage_webhooks` in
    `tests/roles.rs`, the audit link test and the `webhook.created` sentence, and see
    them fail.
  - Build approaches 2 to 5 for `index`, `create`, `store` and `show`: the input and
    `LocalOrHttps`, the routes, the audit entries, the shared ability, the sidebar link,
    `Webhooks/Index`, `Create` and `Show` without Rotate, and `webhook-form.tsx`.
  - Done when: the Rust tests, `npm test`, `npm run types:check` and `npm run check`
    pass.
  - Commit: `feat(CQR-261): list, create and show webhooks`.
- [ ] **3. Edit, delete and rotate a webhook's secret**
  - Write the update, rotate and delete tests and the other three sentences, and see
    them fail.
  - Build `edit`, `update`, `destroy` and `webhooks::secrets::update`, `Webhooks/Edit`
    with its delete dialog, and Rotate on the page.
  - Check in the built-in browser, per "Checks beyond the tests".
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-261): edit, delete and rotate a webhook's secret`.
- [ ] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `features/admin-ui/README.md` and `.cycles/README.md`.
  - Commit: `docs(CQR-261): record the as-built webhooks`.
- [ ] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/sdk-subscribe-to-changes`, stacked on
    #59.
  - Move CQR-261 to In Review and link the PR.
  - Commit: `docs(CQR-261): hand off the cycle`.
