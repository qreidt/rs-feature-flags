# Plan: Add and edit rules in a dialog

CQR-269. Planned 2026-12-16. The brief is in [`request.md`](./request.md), the design in
the [redesign plan](../../features/admin-ui/redesign.md).

**Size:** medium. Two slices: the flag page gets every saved group, then the dialog replaces
the two pages. They share one form, so the pages can't stay once it belongs to the dialog. The
phone check with twenty conditions comes before that commit.

## Approach

### 1. Every saved group

- `flags::show` sends every saved group with `GroupSummary::all()`. `named_in` then has no
  user and goes.

### 2. The dialog in place of the pages

- `components/rule-dialog.tsx`: a 3xl Catalyst `Dialog` titled "Add rule" or "Edit rule 2",
  with the environment's key. Its description says where the change goes: draft revision 7, or
  a new draft. Headless UI unmounts a closed dialog, so each opening starts from the saved
  rule.
- `components/targeting-rule-form.tsx` becomes the dialog's body and footer. It keeps the
  condition editor, the value input and the identifier select, in the order Description,
  Conditions, Serve, Rollout. The footer has "Delete rule" on the left for a saved rule, then
  Cancel and "Save to draft". The dialog closes when a save or a delete succeeds.
- `components/percentage-input.tsx`: the number with its % sign, which the rule card's rollout
  uses too, and a field that puts a native range slider beside it. Both read one text, so a
  number the server refuses stays as typed. A new rollout starts at 10%, as
  on the canvas.
- The Rules card's "Add rule" opens the dialog for the open tab's environment. Each rule
  card's Edit opens it for that rule.
- Delete `pages/Flags/Rules/`, `rules::create`, `rules::edit` and their two routes. The POST,
  PUT and DELETE routes stay as they are.

## Tests

| File                       | Test                                                                 |
|----------------------------|----------------------------------------------------------------------|
| `tests/targeting_rules.rs` | The flag page has every saved group, used or not                     |
| `tests/targeting_rules.rs`, `tests/flag_revisions.rs`, `tests/roles.rs` | The tests of the two pages go, and the write tests beside them stay |

The writes don't change, so their tests are the safety net. The dialog itself is checked in
the browser, as the app has no component tests.

## Risks

- **A long form on a phone.** The kit's dialog is a sheet that scrolls as a whole. Twenty
  conditions are checked at 375 px before the commit that removes the pages.
- **Focus after a delete.** The card that opened the dialog is gone, so there's no button to
  return to. Checked in the browser.
- **Saved links.** A link to the old pages is an error page. Nothing in the app makes one.
