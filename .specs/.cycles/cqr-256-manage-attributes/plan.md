# Plan: List, create, edit and archive attributes at /attributes

CQR-256. Planned 2026-12-11. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 4 hours. It copies `/saved-groups` (CQR-251): a resource
handler, a shared form, three pages, audit events and a `manage_*` permission.

## What changes

| Area          | Today                     | After this cycle                                                          |
|---------------|---------------------------|---------------------------------------------------------------------------|
| Routes        | None for attributes       | `/attributes` index, create, store, edit, update and destroy              |
| Usage         | Nothing counts it         | `AttributeUse`: live or draft rules and saved groups naming each key      |
| Audit log     | No attribute events       | `attribute.created`, `updated`, `archived`, `unarchived` and `deleted`    |
| Shared props  | `auth.can` has 7 keys     | `manage_attributes` too, from `AttributePolicy::create`                   |
| Pages         | None                      | `Attributes/Index`, `Create` and `Edit`, on a shared `AttributeForm`      |
| Sidebar       | Saved groups, Environments | Attributes between them                                                  |

Rules don't read the schema yet. CQR-257 does that.

## Approach

### 1. Usage counts

`AttributeUse { rules: usize, groups: usize }` in `src/models/attribute.rs`.

- `AttributeUse::all()` returns a `BTreeMap` of key to counts, from two queries:
  - Rules: `targeting_rules` joined to their revision and flag, kept when the revision
    is the flag's published one or a draft, as `SavedGroup::uses` does. Each rule names
    the attribute of every condition whose operator reads one, plus its
    `hash_attribute` when it has a rollout percentage. Rules count once per
    `origin_id`, so a live rule and its draft copy are one rule.
  - Groups: an ID group names its `attribute`; a condition group names each condition's
    attribute.
- `AttributeUse::of(key)` reads one key from it. `is_unused()` when both are 0.

### 2. The handler

`src/http/handlers/attributes.rs`, behind `Authenticate`:

- `NewAttribute`, authorized by `AttributePolicy::create`:
  - `key`: `bail`, required, at most 64, `\A[A-Za-z_][A-Za-z0-9_.-]*\z` ("letters,
    digits, dashes, underscores and dots, starting with a letter or underscore"),
    `create` reserved, unique.
  - `data_type`: required `DataType`.
  - `enum_values`: the textarea's text, `Option<String>`.
  - `description`: at most 1000. `identifier`: `#[serde(default)] bool`, since a browser
    leaves an unticked switch out.
- `EditAttribute`, authorized by `AttributePolicy::update`: `enum_values`,
  `description`, `identifier`, and `archived: Option<bool>`. No key or data type field,
  so neither can change. `None` keeps `archived`, so saving the form never unarchives.
- `enum_values(data_type, text)`: for an enum, split on lines, trim, drop blanks and
  repeats, keep order; none is "Enter at least one value.", more than 100 is "Enter at
  most 100 values.", one over 100 characters is "Each value may have at most 100
  characters." Any other type saves `[]`, whatever was sent.
- `index`: every attribute by key, each flattened with its `rules` and `groups`.
- `create`: authorizes, renders the form. `store`: creates, records
  `attribute.created` with `{ "data_type": ... }`.
- `edit`: every role; viewers get it read-only. Props `attribute` and `uses`.
- `update`: records `attribute.updated` with what changed in `description`,
  `enum_values` and `identifier`, if anything did, and `attribute.archived` or
  `attribute.unarchived` when `archived` flips. One transaction.
- `destroy`: authorizes, refuses while in use: "2 rules and 1 saved group use it.
  Archive it instead." Otherwise records `attribute.deleted` and deletes.
- Routes in `src/routes/web.rs` after the saved groups'.

### 3. Audit and permissions

- `audit.rs`: `Attribute => "attribute", key`.
- `audit_events.rs`: attribute events link to `/attributes/{key}/edit` while it exists.
- `HandleInertiaRequests` shares `manage_attributes` from `AttributePolicy::create`.
- `audit-events.ts`: an Attributes subject filter, `attribute` read as code, and
  `archived` and `unarchived` verbs.

### 4. The pages

- Types: `DataType`, `Attribute`, `AttributeUse`, `AttributeRow`, and
  `Can.manage_attributes`.
- `resources/js/lib/attributes.ts`: `describeUse(use)`, "3 rules, 1 group", or `''`
  when unused, with a Vitest table.
- `DataTypeBadge`, colored like `FlagTypeBadge`.
- `AttributeForm`: key and data type as inputs on create, disabled on edit; Values, a
  textarea shown only for enum; description; an Identifier switch. `readOnly` for
  viewers.
- `Attributes/Index`: the table, key with an Identifier badge, type, description and
  Used by. An Archived section below, where editors get Unarchive. An `EmptyState`
  saying rules still take any attribute name until the first one is added.
- `Attributes/Create` and `Attributes/Edit`. Edit's header has Archive or Unarchive,
  and Delete only when unused. Archive and Unarchive send the saved values with
  `archived` flipped. A refused delete shows the server's message as an alert.
- The sidebar gets Attributes after Saved groups, with a tag icon.

### 5. Tests

`tests/attributes.rs`:

| Test                                              | Checks                                                       |
|---------------------------------------------------|--------------------------------------------------------------|
| A guest is sent from every route to sign in       | Every route, and nothing changes                             |
| The list sends every attribute with its uses      | By key, archived included, `rules` and `groups` on each      |
| Uses count live and draft rules and groups        | Live and draft copies once, discarded drafts and rollout-less hash attributes not at all, both group kinds |
| Creating an enum keeps its values in order        | Trimmed, blanks and repeats dropped, the created event       |
| Values are ignored for other types                | A number saves `[]`                                          |
| Bad input is rejected                             | Bad keys, reserved and taken keys, no type, an enum without values, too many and too long values |
| A dotted key works in every route                 | `account.plan`'s edit page, update and delete                 |
| Viewers can't write and editors can               | 403s for the create page, store, update and destroy          |
| The edit page goes to every role                  | `attribute` and `uses`, 404 for an unknown key               |
| Updating keeps the key and type                   | Ignored fields, the updated event's changes, nothing on a resave |
| Archiving and unarchiving record events           | `archived` flips both ways, the form's save keeps it         |
| An attribute in use can't be deleted              | The refusal, then the delete and its event once unused       |

`tests/roles.rs` adds `manage_attributes` per role; `tests/audit_log.rs` adds the
attribute link. Vitest: `describeUse` and the new audit sentences.

## Risks

- **A dot in a route key.** If the router treats `account.plan` as a file extension,
  the edit route 404s; then the key regex drops dots and the plan records it.
- **`#[serde(flatten)]` on a model.** If the model's `Serialize` won't flatten, the row
  copies the fields it needs.
