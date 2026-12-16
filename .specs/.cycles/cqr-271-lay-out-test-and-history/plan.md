# Plan: Lay out Test and History

CQR-271. Planned 2026-12-16. The brief is in [`request.md`](./request.md), the design in
the [redesign plan](../../features/admin-ui/redesign.md).

**Size:** small. Two slices, one per tab. Only the React pages change.

## Approach

### 1. Test

- `Flags/Evaluations/Create` becomes two cards, side by side from `xl` up and stacked below
  that. The attributes are on the left.
- The right card is "What this user gets". It names the revision it evaluates, then has a row
  per environment: the key, the value or "No value", and the reason with the rule's
  description. Before the first run it says to choose Evaluate, and with no environments it
  says so.
- The form already keeps what was typed, through `preserveState`. Nothing changes there.
- The results are announced to screen readers, since they appear away from the button.

### 2. History

- `Flags/Revisions/Index` becomes a card with a list in place of the table, and Recent changes
  in a second column from `xl` up.
- Each item has the number as a link, the status badge, the comment, the summary, the people
  and the date.
- The draft has Review for everyone, since viewers can open the review too. Past published
  revisions have Restore for those who change flags, disabled while a draft is open. A note
  under the list says what Restore does, or that the open draft has to go first.
- `components/restore-button.tsx` holds the restore request. A revision's own page uses it too.

## Tests

No prop, route or sentence changes, so there's no new test. The existing ones cover what the
pages rely on: `tests/evaluations.rs` for the results and the revision they ran on, and
`tests/flag_revisions.rs` for the history's rows, Restore opening the review, and the 404 for
restoring a draft, a discarded or the live revision.

## Risks

- **The reason to restore is decided twice.** The server sends `restorable` to a revision's
  page but not to the history's rows. The list derives it from the status and the live
  revision's id, as `RevisionStatusBadge` does. The server still refuses anything else.
