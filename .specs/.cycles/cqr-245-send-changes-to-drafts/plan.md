# Plan: Send every flag change to a draft

CQR-245. Planned 2026-12-10. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** large, about 8 hours. Six write handlers move onto the draft, the payload
listeners learn to skip it, and the flag page gains a banner, tabs and Discard. Most
existing write tests change, since a write no longer touches the rows they read back.

## What changes

| Area                         | Today (CQR-244)                          | After this cycle                                                        |
|------------------------------|------------------------------------------|-------------------------------------------------------------------------|
| Switch, rules, order, rollout | Change the live revision                | Change the flag's draft, opened by the first change                     |
| Default value                | Changes the flag and the live revision   | Changes the draft when it differs; otherwise nothing opens              |
| Key, description, project    | Save at once                             | Unchanged                                                               |
| Payload version              | Bumped by any row or rule write          | Bumped only by rows and rules of a live revision                        |
| A protected environment      | 403 for editors                          | Editors change it in the draft; step 3 keeps publishing it to admins    |
| Flag page                    | The live revision                        | A draft banner with its change count and Discard, Draft and Live tabs   |
| Test attributes              | The live revision                        | The revision of the open tab                                            |

## Approach

### 1. The draft

In `src/actions/revisions.rs`:

- `open_draft(&flag)`: the flag's draft, if it has one.
- `draft(&flag, &user)`: the flag's draft, opened when there's none. Called inside the
  write's transaction. It locks the flag's row first, so two first changes at once
  open one draft between them; the partial unique index from CQR-244 backs that up.
  The new revision takes the next number, the live default value and the user as
  `created_by`, then copies the live rows and their rules, `origin_id`s kept.
- `copy_in(&revision, &environment, &rule)`: the URL's rule as it is in `revision`. The
  rule must be one of this flag's in this environment, in any revision; the copy is the
  rule in `revision`'s row for that environment with the same `origin_id`. No copy is a
  404, which is what a rule deleted in the draft gets.
- `FlagRevision::find_with_rows(id)`: a revision with its rows, oldest first, and their
  rules in order, for the flag page, Test attributes and the copy.

### 2. Writes

Every write runs in `db::transaction`, so a 404 after the draft opened rolls the draft
back too:

- `flags::environments::update` upserts the switch on `(draft, environment)`.
- `rules::store` finds or creates the draft's row, off, and adds the rule last.
- `rules::update` and `destroy`, `position::update` and `rollout::update` work on
  `copy_in(&draft, ..)`. The move locks and swaps within the draft's row.
- `rules::edit` shows `copy_in` of the open draft, or of the live revision when there's
  none, without opening anything.
- `flags::update` saves description and project on the flag at once. The default value
  goes to the draft only when it differs from the one the page shows, the draft's when
  one is open, so saving a description alone opens no draft. `flags::edit` passes that
  value as `default_value`.

`FlagPolicy::update_environment` goes: with every change drafted, writes need only
`FlagPolicy::update`, and `changeable_environments` and the page's lock go with it.
Step 3 adds the publish rule for protected environments.

### 3. Payload versions

`bump_on!` keeps `Flag` and `Environment`. `FlagEnvironment` and `TargetingRule` events
bump only when the row belongs to its flag's live revision, which one query checks.
Copying a draft, writing to it and discarding it leave apps' cached payloads alone.

### 4. Discard

`src/http/handlers/flags/revisions.rs`, `destroy`, takes
`DELETE /flags/{flag}/revisions/{flag_revision:number}`: the custom key scopes the
revision to the flag. It needs `FlagPolicy::update`, sets a draft's status to
`discarded` with one conditional update, so a revision that isn't a draft any more is a
404, and returns to the flag page.

### 5. The change count

The banner's "3 changes" needs a comparison, which step 3's review needs too, so it's
built here: `revisions::diff(&from, &to)`, a pure function over `Snapshot`s, plain data
built from a loaded revision. It lists the default value, each environment's switch
(no row is off with no rules), and rules matched by `origin_id`: added, removed,
edited (description, conditions or value), a new rollout (percentage or attribute), and
moved, where a rule counts as moved only when it's outside the longest run of rules
kept in the same order, so a swap is one move and an insert moves nothing. The banner
shows the list's length. Step 3 renders the list.

### 6. The flag page

- `flags::show` passes `live`, `draft` (or null), `changes` and `environments`.
- `Flags/Show`: with a draft, an amber banner, "Draft revision 5 · 3 changes · not live
  yet" with Discard behind a dialog ("Discard revision 5?" … "Apps keep revision 4."),
  then Draft and Live tabs, a `tablist` of two buttons. The Draft tab edits; the Live
  tab shows switches as badges and no rule controls. Without a draft the page shows the
  live revision, editable, and the first change brings the banner. The default value
  and "Everyone else gets" read the shown revision. A protected environment carries a
  zinc "Protected" badge.
- "Review and publish" waits for step 3, which adds the page it opens.
- Test attributes posts the shown revision's `number`; `evaluations::store` evaluates
  that revision of the flag, the live one when none is sent. The form keeps state, so
  the tab survives the redirect.
- The rule pages and the edit form say a save changes the draft, and the rule's delete
  dialog no longer says it can't be undone.

## Tests

| File                       | Test                                                          |
|----------------------------|---------------------------------------------------------------|
| `tests/revision_diff.rs`   | No changes; the default value; a switch, and no row as off; a rule added, removed, edited, with a new rollout; a swap as one move; an insert moving nothing |
| `tests/flag_revisions.rs`  | The first toggle opens draft 2 with a copy of the live rows and rules, origins kept, by its user, and leaves the payload, the API and the version alone |
| `tests/flag_revisions.rs`  | A second user's change lands in the same draft                |
| `tests/flag_revisions.rs`  | Editing, moving, changing the rollout of and deleting a live rule's id change its draft copy, not the live rule |
| `tests/flag_revisions.rs`  | A rule deleted in the draft is a 404, and the 404 opens no draft |
| `tests/flag_revisions.rs`  | Description and project save at once; a new default value goes to the draft; an unchanged one opens nothing |
| `tests/flag_revisions.rs`  | Discard marks the draft discarded, leaves live alone, and the next change opens number 3; discarding a non-draft is a 404; viewers can't |
| `tests/flag_revisions.rs`  | The flag page sends `draft` and `changes`, and Test attributes evaluates the posted revision |
| `tests/roles.rs`           | An editor's writes in a protected environment land in the draft |
| Existing write tests       | Read back the draft's rows and rules; payload version tests expect draft writes to leave the version alone |

## Risks

- **Many existing tests read back live rows after a write.** They move to a helper that
  reads the flag's draft. The behavior they check stays the same.
- **`copy_in` on an edit page loaded from the Live tab.** The tab has no controls, so
  only a stale page or a hand-typed URL can reach it, and it resolves by origin either
  way.
