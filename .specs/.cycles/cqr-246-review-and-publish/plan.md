# Plan: Review and publish a draft

CQR-246. Planned 2026-12-10. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 5 hours, an hour under the ticket: CQR-245 already built
`revisions::diff`, its `Snapshot`s and their unit tests for the banner's count, one per
kind of change. This cycle adds what the review needs on top, the page, Publish and its
rule.

## What changes

| Area                   | Today (CQR-245)                           | After this cycle                                                     |
|------------------------|-------------------------------------------|----------------------------------------------------------------------|
| A draft                | Waits or is discarded                     | Reviewed at `/flags/{flag}/revisions/{number}` and published         |
| Publish                | None                                      | One transaction: status, people, comment, the flag's pointer and default value, one payload bump |
| Protected environments | Editors draft changes to them             | Only admins publish a draft that reaches one                         |
| The flag page banner   | Discard                                   | Review and publish, and Discard; "Published revision 5" after a publish |

## Approach

### 1. Which environments a draft reaches

`revisions::reached(&to, &changes)`, pure, beside `diff`: the environment ids the
changes touch, plus, for a new default value, every environment where `to` is on,
since that's where the default is served. It closes CQR-236's gap of an editor
changing the default value a protected environment serves. `Change::environment_id()`
returns the id each per-environment change carries.

### 2. The publish rule

`FlagPolicy::publish(user, flag, protected)`, where `protected` is the protected
environments the draft reaches: admins always, editors when it's empty, viewers never.
The review page asks the same policy, so its disabled Publish and the server's 403
can't disagree.

### 3. Publish

`revisions::publish(&flag, &revision, &user, comment)`, in one transaction: lock the
flag's row, re-read the revision and 404 unless it's still a draft, set it
`published` with `published_by`, `published_at` and the comment, then point the flag
at it and copy its default value with one model update. That update fires
`Updated<Flag>`, the one bump; the revision's own update and its rows fire nothing that
bumps.

`flags::revisions::publications::store` takes
`POST /flags/{flag}/revisions/{flag_revision:number}/publications` with
`PublishRevision { comment }` (optional, at most 1,000 characters). It loads the draft
and the live revision, diffs them, refuses an empty diff with a 422, authorizes
`publish` with the protected environments reached (403), publishes, flashes
`published` with the number and returns to the flag page, which then has no draft and
shows the live revision.

### 4. The review page

`flags::revisions::show` takes `GET /flags/{flag}/revisions/{flag_revision:number}`. It
passes the revision with its `creator`, the live revision's number, `changes`, every
environment, and `blocked_by`, the keys of the protected environments that keep this
user from publishing (empty when they may). A revision other than the open draft shows
read-only; step 4 decides what it compares with.

`Flags/Revisions/Show`:

- A back link to the flag, "Revision 5" with an amber Draft badge, and "Opened by Ana
  Souza on 7 Dec 2026. Compared with revision 4, live."
- "Default value: unchanged, `false`", or `false` → `true`.
- Each environment, by id, with a Protected badge where it applies: "Unchanged", or a
  list of changes, each a sentence with a colored left border: green for added, red for
  removed, amber otherwise. Rule sentences reuse the flag page's, moved into
  `components/rule-sentence.tsx`.
- A Comment textarea and Publish. For an editor blocked by protection, Publish is
  disabled with "An admin has to publish changes to production". With no changes: "There's
  nothing to publish." and Discard, which `components/discard-draft.tsx` now shares with
  the flag page's banner.

`lib/revision-changes.ts` groups the changes by environment and words the ones that
aren't rules (`describeSwitch`, `describeDefault`), with Vitest rows per kind.

### 5. The flag page

The banner gains "Review and publish", linking to the review page. With a `published`
flash, a green notice reads "Published revision 5" above the page's sections.

## Tests

| File                       | Test                                                          |
|----------------------------|---------------------------------------------------------------|
| `tests/revision_diff.rs`   | `reached`: each change's environment; a new default value reaching every environment the draft has on; nothing for no changes |
| `tests/flag_revisions.rs`  | The review page lists the draft's changes, the live number and an empty `blocked_by` for an editor on unprotected environments |
| `tests/flag_revisions.rs`  | Publishing makes the draft live in the payload, the API and the flag page, records the people and comment, copies the default value, and bumps the version exactly once |
| `tests/flag_revisions.rs`  | An editor gets `blocked_by` and a 403 for a draft reaching a protected environment, by a rule or by the default value; an admin publishes it |
| `tests/flag_revisions.rs`  | An empty draft is a 422; a published or discarded revision is a 404; a viewer gets a 403 |
| `tests/flag_revisions.rs`  | After a publish, the next change opens a draft copying the new live revision |
| `revision-changes.test.ts` | The switch and default value sentences, and grouping by environment |

## Risks

- **The policy's third argument.** If `#[policy]` can't take a slice, the protected
  keys go as a `Vec`. The page and the 403 still share it.
- **Two publishes at once.** The flag's row lock serializes them, and the second finds
  the revision published and 404s.
