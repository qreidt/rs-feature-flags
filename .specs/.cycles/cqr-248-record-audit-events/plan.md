# Plan: Record every admin change in an audit log

CQR-248. Planned 2026-12-10. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small to medium, about 4 hours. One table and one function; the rest is a
call in each of about twenty write paths, and a test for each.

## What changes

| Area           | Today                     | After this cycle                                                         |
|----------------|---------------------------|--------------------------------------------------------------------------|
| `audit_events` | None                      | One row per admin change: who, what, to what, when, with its details     |
| Write handlers | Write                     | Write, then record, in the same transaction                              |

## Approach

### 1. Table and model

`create_audit_events_table`: `id`, `user_id` (`nullable()`, `null_on_delete()`),
`user_name` (string), `action` (string, 64), `subject_type` (string, 32), `subject_id`
(big integer, no foreign key: the subject may be deleted), `subject_label` (string),
`details` (`jsonb`) and `created_at`, with no `updated_at`. Indexes on `created_at`, on
`(subject_type, subject_id)` and on `user_id`, for step 6's list and filters.

`src/models/audit_event.rs`: `AuditEvent` with `#[belongs_to] user:
BelongsTo<Option<User>>`. No factory: events come from `record`.

### 2. Recording

`src/actions/audit.rs`:

- `Subject { kind, id, label }`, and `audit::Audited`, implemented by `Flag`,
  `Environment`, `SdkConnection`, `Project`, `ApiKey`, `User` and `Invitation`, so a
  handler passes the model: `audit::record(&user, "flag.created", &flag, details)`.
  The label is the key for flags, environments and projects, the name for connections,
  keys and users, and the email for invitations.
- `record` inserts with `created_at` now and the user's id and name. It runs on the
  caller's connection, so inside a transaction it commits or rolls back with the write.
- `audit::changes()`, a small builder: `.field("role", &from, &to)` adds
  `{"role": {"from": …, "to": …}}` only when the two differ, so an update that changes
  nothing records `{}`.

Revision actions take the flag as their subject and the revision number in their
details: `revision.opened` from `revisions::draft` and `restore` when they open one,
`revision.discarded`, `revision.published` with the comment and `summarize`'s line,
and `revision.restored` with the restored number.

### 3. Each write

| Action                    | Where                              | Details                                             |
|---------------------------|------------------------------------|-----------------------------------------------------|
| `flag.created`            | `flags::store`                     | value type and default value                        |
| `flag.updated`            | `flags::update`                    | changed description and project; a new default value goes to the draft and records `revision.opened` when it opens one |
| `flag.deleted`            | `flags::destroy`                   | none                                                |
| `revision.opened`         | `revisions::draft`, `restore`      | number                                              |
| `revision.discarded`      | `flags::revisions::destroy`        | number                                              |
| `revision.published`      | `publications::store`              | number, comment, summary                            |
| `revision.restored`       | `restorations::store`              | the restored number and the new draft's             |
| `environment.*`           | `environments::store`, `update`, `destroy` | changed key, description and protection      |
| `sdk_connection.*`        | `sdk_connections::store`, `update`, `destroy` | environment and project on create; a changed name |
| `project.*`               | `projects::store`, `update`, `destroy` | changed name and description                    |
| `api_key.created`, `deleted` | `api_keys::store`, `destroy`    | environment and project, never the secret or hash   |
| `user.role_changed`, `removed` | `users::update`, `destroy`     | `{"role": {"from", "to"}}`                          |
| `invitation.created`, `revoked`, `accepted` | `invitations::store`, `destroy`, `invitation_acceptances::store` | role; never the token or its hash; the accepting user is the actor |

Handlers without a transaction get one around the write and the record. A write that
fails validation, authorization or its own checks returns before recording.

## Tests

`tests/audit_log.rs`, one test per group: the flag's three actions; a draft's four;
environments, connections and projects; API keys, with the secret absent from every
event; roles and removals; invitations, with the token absent; a denied write and an
invalid one recording nothing; a removed user's events keeping their name and losing
their id.

## Risks

- **A model with `created_at` alone.** If `#[model]` insists on `updated_at`,
  `record` sets `created_at` itself and the column list follows; the table stays
  append-only either way.
