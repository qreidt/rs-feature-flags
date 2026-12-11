# Plan: Browse past revisions and restore one

CQR-247. Planned 2026-12-10. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small to medium, about 4 hours. The comparison, the review page and the
status badge exist; this cycle points the review at the right base, adds a summary, a
list and Restore.

## What changes

| Area                  | Today (CQR-246)                          | After this cycle                                                     |
|-----------------------|------------------------------------------|----------------------------------------------------------------------|
| What a review compares | Always the live revision                 | The revision published just before it; for the open draft, that's the live one |
| History               | None                                     | `/flags/{flag}/revisions`, newest first, with a one-line summary each |
| A past revision       | Its review page, compared with live      | Read-only, compared with the one before it, with Restore             |
| The flag page         | No revision number                       | "Live: revision 4", linking to the history                           |

## Approach

### 1. The base of a revision

`revisions::base_of(&flag, &revision)`: the newest `published` revision numbered below
it, or none for revision 1. The live revision is always the newest published one, since
every publish makes the next number live, so for the open draft the base is the live
revision and Publish behaves as before. `Review` carries `base: Option<FlagRevision>`
in place of `live`, and a revision with no base compares with an empty `Snapshot` that
has the same default value: every environment it turns on reads as switched on, with
its rules added.

### 2. The summary

`revisions::summarize(&changes, &keys)`, pure, beside `diff`: one line, environments in
id order, joined by " · ": "default value changed" first when it is, then per
environment "switched on" or "switched off" and "1 rule changed" or "3 rules changed",
counting every rule change once. No changes reads "No changes". `keys` maps environment
ids to keys, so a deleted environment, which no row can still name, never shows.
Revision 1 reads "Created" in the list, not its comparison with nothing.

### 3. The history

`flags::revisions::index` takes `GET /flags/{flag}/revisions` and passes the flag and
its revisions newest first, each with `creator` and `publisher` and its `summary`. It
loads every revision with its rows and rules in one nested eager load, so summaries cost
four queries however many revisions there are.

`Flags/Revisions/Index`: a back link to the flag, "Revisions", and a table: `#` linking
to the review page, `RevisionStatusBadge`, who made it and who published it, the date
(published, else created), the comment, and the summary. The table scrolls sideways on
a narrow screen, as the other lists do.

### 4. Restore

`revisions::restore(&flag, &revision, &user)`, in one transaction: lock the flag's row,
refuse with a 409 if a draft is open, and open a draft copied from `revision` rather
than the live one. `draft` and `restore` share one copy function, so copies keep their
`origin_id`s either way.

`flags::revisions::restorations::store` takes
`POST /flags/{flag}/revisions/{flag_revision:number}/restorations`, needs
`FlagPolicy::update`, 404s anything but a published revision that isn't live, and
redirects to the new draft's review page. Nothing is published.

### 5. The pages

- `Flags/Revisions/Show` says what it compares with: "Compared with revision 4, live",
  "Compared with revision 2, published before it", or "The flag's first revision." The
  publish form stays for the open draft only. A past published revision that isn't
  live gets "Restore this revision" for those who change flags, or "Discard the open
  draft first", linking to the open draft's review, when one is open.
- `flags::revisions::show` passes `base` and `open_draft` (its number, or null).
- `Flags/Show`: "Live: revision 4" beside the project, linking to the history.

## Tests

| File                       | Test                                                          |
|----------------------------|---------------------------------------------------------------|
| `tests/revision_diff.rs`   | `summarize`: no changes, the default value, switches, rule counts, several environments, an unknown environment left out |
| `tests/flag_revisions.rs`  | The history lists every revision newest first with statuses, people, comment and summary |
| `tests/flag_revisions.rs`  | A past revision compares with the one published before it; revision 1 with nothing; the page says whether it can be restored |
| `tests/flag_revisions.rs`  | Restoring opens a draft equal to the old revision and goes to its review; publishing it brings the old payload back |
| `tests/flag_revisions.rs`  | Restore is a 409 with a draft open, a 404 for the live, a draft or a discarded revision, and a 403 for a viewer |

## Risks

- **Changing what a review compares with.** CQR-246's tests check the draft against
  live, which this keeps; the risk is a draft whose base isn't live, which the
  "newest published is live" invariant rules out.
