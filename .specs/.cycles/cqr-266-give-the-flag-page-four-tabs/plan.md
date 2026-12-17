# Plan: Give the flag page four tabs

CQR-266. Planned 2026-12-16. The brief is in [`request.md`](./request.md), the design in
the [redesign plan](../../features/admin-ui/redesign.md).

**Size:** large. It moves sections between pages, so it goes in three slices that each
leave the app working: the header, then Review, then Test.

## Approach

### 1. The header

- `actions::revisions::heads(&flag)` loads the live revision and the open draft with their
  rows, as `flags::show` does today. `Heads::changes` counts what the draft changes.
- `flags::header(&flag, &heads, &view)` returns `Header`: the project, the live revision's
  number, the draft's number and change count, and `viewing_live`. It takes the loaded
  revisions, so Overview and Test don't load them twice.
- `RevisionView` is the query `?view=live`. It only counts while a draft is open.
- `lib/flag-tabs.ts` has `flagTabs`, the tabs and their links. Overview and Test keep
  `?view=live` between them.
- `layouts/flag-layout.tsx` draws the header, with `LinkTabs` from CQR-265, the picker and
  the actions as the kit's `Dropdown`, and the draft bar. `LinkTabs` scrolls sideways on a
  phone.
- `Flags/Show` drops what the header says and reads `viewing_live` in place of its own tab
  state. Its default value moves under the environments, as in the canvas.
- History uses the layout, and Recent changes moves to it.

### 2. Review and publish

- `flags::draft::show` renders `Flags/Draft` with `review`, null when no draft is open.
- `components/revision-changes.tsx` takes the list of changes out of `Flags/Revisions/Show`,
  for both pages.
- `flags::revisions::show` redirects the open draft to `/draft`, so it returns a `Response`.
  It no longer needs `blocked_by`, and the header has the open draft's number.
- Restoring redirects to `/draft`.

### 3. Test

- `flags::evaluations::create` renders `Flags/Evaluations/Create` with the shown revision.
- Evaluating redirects there, with `?view=live` when a draft is open and the live revision
  was evaluated. Otherwise the page would show the draft beside the live results.
- The picker keeps the page's state, so the attributes stay when the revision changes. The
  results go, since they are flashed for one page.

## Tests

| File                       | Test                                                                   |
|----------------------------|------------------------------------------------------------------------|
| `lib/flag-tabs.test.ts`    | The tabs' links, the count, the current one, and `?view=live` kept     |
| `tests/flag_revisions.rs`  | Every tab has the same header, without a draft and with one            |
| `tests/flag_revisions.rs`  | `?view=live` counts only while a draft is open                         |
| `tests/flag_revisions.rs`  | `/draft` with no draft has no review                                   |
| `tests/flag_revisions.rs`  | The review tests move to `/draft`, and the draft's number redirects    |
| `tests/flag_revisions.rs`  | Restoring redirects to `/draft`                                        |
| `tests/evaluations.rs`     | Evaluating returns to Test, on the revision evaluated                  |
| `tests/audit_log.rs`       | The history sends the last five events                                 |

## Risks

- **A layout that outlives its page.** Inertia keeps the layout mounted between tabs. Only
  the menus and dialogs hold state there, and each closes before its visit.
- **Links to the old review URL.** They redirect.
