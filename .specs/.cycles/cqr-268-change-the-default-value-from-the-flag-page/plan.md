# Plan: Change the default value from the flag page

CQR-268. Planned 2026-12-16. The brief is in [`request.md`](./request.md), the design in
the [redesign plan](../../features/admin-ui/redesign.md).

**Size:** small. Two slices: the new way in, then the old one goes.

## Approach

### 1. On the Overview

- `src/http/handlers/flags/default_value.rs`: `update` takes `PUT
  /flags/{flag}/default-value`. `EditDefaultValue` checks `default_value` with
  `FitsValueType` against the flag's stored type, and authorizes `FlagPolicy::update`. The
  body is the half of `flags::update` that compares with the current revision and writes to
  the draft.
- `components/default-value-control.tsx`: for a boolean, a `Select` that saves on change and
  takes its value from the server, as the role select on Users does. For the other types,
  `FlagValue` and an Edit button that opens a dialog with `DefaultValueInput`. The dialog
  closes when the save succeeds, so an error keeps it open with what was typed.
- The last row of the Rules card shows the control to those who change flags, and the value
  to everyone else and on the live view.

### 2. Off the details form

- `EditFlag`, `flags::edit` and `Flags/Edit` lose the default value. `EditFlag` then needs
  no `ValidatesRequest` of its own, so it uses the `authorize` attribute like its siblings.
- A default value sent to `PUT /flags/{flag}` is ignored, like a key or a type.

## Tests

| File                      | Test                                                                  |
|---------------------------|-----------------------------------------------------------------------|
| `tests/flags.rs`          | Each type's new value waits in the draft                              |
| `tests/flags.rs`          | A value that doesn't fit the stored type is a field error, for each type that can fail, and opens no draft |
| `tests/flags.rs`          | An unchanged value opens no draft                                     |
| `tests/flags.rs`          | The details save with no draft, even when a default value comes along |
| `tests/roles.rs`          | A viewer gets a 403 from the new route, and an editor gets through    |
| `tests/flag_revisions.rs`, `tests/audit_log.rs` | The tests that change a default value use the new route |

## Risks

- **An old open tab of the edit form.** It would send a default value that is now ignored.
  The admin is one app deployed at once, and the page shows the value after saving.
