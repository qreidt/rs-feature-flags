# Plan: Add webhooks at /webhooks

CQR-261. Planned 2026-12-11. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 4 hours. One table and model, a resource handler with a
sub-resource, four pages, and the audit log and sidebar entries every admin resource gets.

## What changes

| Area          | Today                          | After this cycle                                                           |
|---------------|--------------------------------|----------------------------------------------------------------------------|
| Tables        | No `webhooks`                  | `webhooks`, its secret encrypted with the app key                          |
| Routes        | None                           | `/webhooks` with the seven resource actions, and `PUT /webhooks/{webhook}/secret` |
| Shared props  | `auth.can` has 8 abilities     | Also `manage_webhooks`, admins only                                        |
| Sidebar       | Users is the only admin link   | Webhooks after API keys, admins only                                       |
| Audit log     | 9 subject types                | Also `webhook`: created, updated, deleted and secret rotated               |
| Dependencies  | —                              | `url`, already in `Cargo.lock` through the framework, to read a URL's host |

Nothing is delivered yet: CQR-262 sends to these webhooks.

## Approach

### 1. Table and model

`database/migrations/2026_12_11_200000_create_webhooks_table.rs`:

```rust
table.id();
table.string("name").length(100);
table.text("url");
// Null hears every environment.
table.foreign_id("environment_id").nullable().constrained().cascade_on_delete();
table.jsonb("events").default("[]");
table.text("secret");
table.boolean("enabled").default(true);
table.timestamps();
```

`src/models/webhook.rs`, with its policy and factory, per the repo's convention:

- `Webhook { id, name, url, environment_id: Option<u64>, events: Json<Vec<WebhookEvent>>,
  #[serde(skip)] secret: Encrypted<String>, #[default] enabled: bool, created_at,
  updated_at, #[belongs_to] environment: BelongsTo<Option<Environment>> }`. The secret
  never serializes; the page passes it as its own prop.
- `WebhookEvent`, `#[serde(rename = "flags.published")] FlagsPublished` and
  `#[serde(rename = "saved_group.updated")] SavedGroupUpdated`, a plain serde enum.
  `WebhookEvent::ALL` lists them for the form, and CQR-262 adds `Ping`.
- `Webhook::new_secret()`: `format!("whsec_{}", str::random(32))`. Called by the store
  handler, the factory and the rotate handler.
- `WebhookPolicy`: `view_any`, `create`, `update` and `delete`, each `user.is_admin()`.

### 2. Validation

```rust
#[laravel::input(fills = Webhook)]
#[validate(authorize(WebhookPolicy::create))]
pub struct NewWebhook {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(bail, required, max_length(2048), url, LocalOrHttps)]
    pub url: String,
    #[validate(exists(Environment::id).message("Choose an environment from the list."))]
    pub environment_id: Option<u64>,
    #[serde(default)]
    #[validate(required.message("Choose at least one event."), distinct)]
    pub events: Vec<WebhookEvent>,
    #[serde(default)]
    pub enabled: bool,
}
```

- `LocalOrHttps`, a `ValidationRule` in the handler: after `url` passes, it parses the
  value with `url::Url` and accepts `https`, or `http` whose host is `localhost` or
  `127.0.0.1`. Otherwise: "The URL must use https, except http://localhost and
  http://127.0.0.1."
- `events` deserializes into the enum, so an unknown name is a field error. A browser
  sends no `events[]` at all when no box is ticked, hence `#[serde(default)]` and
  `required`.
- `enabled` is a switch, absent when off, as Attributes' `identifier`. The create form
  starts it on.
- `EditWebhook` has the same fields, authorized by `WebhookPolicy::update` on the route's
  webhook.

### 3. Handlers and routes

`src/http/handlers/webhooks.rs`, admins only:

- `index`: `authorize(view_any)`, every webhook with its environment, by name.
- `create`: the environments for the select and `WebhookEvent::ALL` with a sentence each.
- `store`: in a transaction, `create!(Webhook { ..input, secret: Webhook::new_secret() })`
  and `webhook.created` with `{url, environment, events, enabled}`; then its page.
- `show`: `authorize(view_any)`, the webhook with its environment, and `secret` as a
  prop.
- `edit`, `update`: the form again; `webhook.updated` with `audit::changes()` over name,
  URL, environment key, events and enabled. Back to the page.
- `destroy`: `webhook.deleted`, then the list.

`src/http/handlers/webhooks/secrets.rs`: `update` authorizes `WebhookPolicy::update`,
writes a new secret, records `webhook.secret_rotated` with `{}`, and returns to the page
with a flash. A sub-resource, as `flags::revisions::publications` is.

`src/routes/web.rs` adds the eight routes beside the others in the `Authenticate` group.

### 4. Audit log

- `src/actions/audit.rs`: `Webhook => "webhook", name`.
- `audit_events::links` adds `Webhook` to the admin-only subjects, linking
  `/webhooks/{id}`.
- `lib/audit-events.ts`: `webhook` among the nouns, not code, and
  `webhook.secret_rotated` as "Ana Souza rotated the secret of webhook Deploy bot";
  `['webhook', 'Webhooks']` in `subjectTypes`.

### 5. Pages and sidebar

- `HandleInertiaRequests` shares `manage_webhooks` from `WebhookPolicy::view_any`;
  `types/index.d.ts` adds it and a `Webhook` type.
- `app-layout.tsx`: navigation items name the ability that shows them, `can:
  'manage_users'` for Users and `can: 'manage_webhooks'` for Webhooks, after API keys,
  with `BellAlertIcon`.
- `Webhooks/Index`: name with a Disabled badge when off, URL, environment badge or "All
  environments", events in monospace. Rows link to the page. An empty state says what
  webhooks are for.
- `components/webhook-form.tsx`, shared by `Create` and `Edit`: name, URL, environment
  select with "All environments", one checkbox per event with its sentence, and the
  Enabled switch.
- `Webhooks/Show`: a description list with name, URL, environment, events, Enabled or
  Disabled, the signing secret with Copy and "Rotate secret" behind a dialog that says
  receivers must switch to the new secret, and the created time. Edit in the header.
- `Webhooks/Edit`: the form, and Delete behind a dialog.

### 6. Tests

`tests/webhooks.rs`:

| Test                                                                 | Shows                     |
|----------------------------------------------------------------------|---------------------------|
| The factory: `whsec_` and 32 letters and digits, events round-trip, enabled by default | decisions 1, 4 |
| The secret column holds ciphertext that decrypts to the secret       | AC 3                      |
| Deleting an environment deletes its webhooks, and keeps all-environment ones | AC 4             |
| Guests are sent to sign in from every route                          | AC 1                      |
| Editors and viewers get 403 from every route, and nothing changes    | AC 1                      |
| The list by name with environments and events, no secret             | decision 5                |
| Creating stores the fields and a new secret, records the event without it | decisions 4, 7       |
| Bad input: remote `http`, malformed URL, no events, unknown event, unknown environment, long name; `http://localhost:3000` and `http://127.0.0.1` pass | AC 2 |
| The page shows the secret                                            | AC 3                      |
| Updating records what changed and keeps the secret                   | decision 7                |
| Rotating changes the secret and records the event without either     | AC 3, AC 5                |
| Deleting removes it and records the event                            | AC 5                      |

Also `manage_webhooks` per role in `tests/roles.rs`, webhook events linking for admins
only in `tests/audit_log.rs`, and four sentences in `audit-events.test.ts`.

## Checks beyond the tests

The built-in browser as the seeded admin, at 375 px and 1280 px, light and dark: the
sidebar link, the empty list, creating one with a refused remote `http` URL first, the
page with the secret and Copy, Rotate through its dialog, editing, and Delete through its
dialog. As the seeded editor: no sidebar link, and `/webhooks` refused.

## Risks

- **`Encrypted<String>` in `create!`.** The docs show `update!` taking the plain value;
  `create!` should match. The model test shows it either way.
- **Checkbox arrays.** Inertia's `<Form>` posts ticked `events[]` boxes as a list. The
  browser check covers the real form, since the tests post JSON.
