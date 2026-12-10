# Plan: Show the audit log at /audit-log

CQR-249. Planned 2026-12-10. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small to medium, about 4 hours. The events exist; this cycle lists them,
words them, and links what still exists.

## Approach

### 1. The list

`src/http/handlers/audit_events.rs`, `index`, takes `GET /audit-log` behind
`Authenticate`, open to every role. `AuditFilter`, a `#[laravel::query]` struct like
`FlagFilter`, has `user` (an id), `subject` (a type) and `flag` (a key). `flag` matches
`subject_type = 'flag'` and `subject_label = key`: a flag's key never changes, so this
finds a deleted flag's events too. Newest first by `id`, `paginate(50)`, `appends`
the filter.

The page also gets `users` by name and the subject types, for the two selects, and
`links`: event id to a URL, for subjects that still exist. One query per subject type
on the page's ids finds them. A flag links to its page, an SDK connection to its
page, a project to `/flags?project={key}`, an environment to `/environments`, an API
key to `/api-keys`, and a user or invitation to `/users`, for admins only, who alone
can open it.

### 2. Recent changes

`flags::show` adds `recent_events`: the flag's last five events, by `subject_id`.

### 3. Sentences

`lib/audit-events.ts`: `describeEvent(event, { subject })` returns sentence parts,
the actor first, the subject marked so the page can link it, keys and labels in code
where they're keys. With `subject: false`, for the flag page, flag and revision
sentences drop " of `checkout-redesign`". One Vitest row per action, 19 in all, and
one for an unknown action. `subjectTypes` names the types for the select.

### 4. Pages

- `AuditLog/Index`: "Audit log", the user and subject selects, each navigating with
  the other filters kept, a line for `?flag=` with a way to clear it, then a list of
  sentences with their time, and the shared `Paginator`. No events: "Nothing recorded
  yet", or "No events match" with filters.
- `app-layout.tsx`: Audit log last in the sidebar, with a clock icon, for everyone.
- `Flags/Show`: "Recent changes" after Test attributes, five sentences without the
  subject, and "See all in the audit log".

## Tests

| File                     | Test                                                          |
|--------------------------|---------------------------------------------------------------|
| `tests/audit_log.rs`     | Every role reads `/audit-log`; a guest goes to `/login`       |
| `tests/audit_log.rs`     | 55 events: page 1 holds the newest 50, page 2 the rest        |
| `tests/audit_log.rs`     | The user, subject and flag filters each narrow the list, and the pagination keeps them |
| `tests/audit_log.rs`     | `links` holds existing subjects only, and users only for admins |
| `tests/audit_log.rs`     | The flag page sends its last five events, newest first        |
| `audit-events.test.ts`   | A row per action, the flag page's short form, an unknown action |
