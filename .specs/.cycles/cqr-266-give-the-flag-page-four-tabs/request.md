# Request: Give the flag page four tabs

|                  |                                                                                          |
|------------------|------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-266](https://linear.app/cqr/issue/CQR-266/give-the-flag-page-four-tabs), team `CQR`, project "rs-feature-flags", milestone "Redesign". Step 4 of 9. Created 2026-12-16. |
| **Branch**       | `feat/flag-page-tabs`, cut from `feat/search-flags`, CQR-265's hand-off. The PR targets that branch. |
| **User framing** | "I want you to start implementing each one of issues for this item. For each of them: start by creating a cycle with plan.md and tasks.md and commit them, start implementing each task inside the cycle, commit after finishing each of them." |
| **Type**         | Design, with two GET routes, shared header data and three redirects.                     |
| **Size**         | Large.                                                                                   |
| **Blocked by**   | [CQR-265](https://linear.app/cqr/issue/CQR-265), in review as PR #64.                    |
| **Blocks**       | CQR-267 to CQR-271, which change one tab each.                                           |
| **Refined**      | No question round. The decisions are in [the redesign plan](../../features/admin-ui/redesign.md). |

> This file records the brief **as received**.

## Goal

Overview, Review and publish, Test and History share one header. Their contents move with
little restyling. Steps 5 to 9 then change one tab each.

## Decisions

| Tab                | Today                                    | After                                       |
|--------------------|------------------------------------------|---------------------------------------------|
| Overview           | `/flags/{flag}`                          | the same                                    |
| Review and publish | `/flags/{flag}/revisions/{draft number}` | `/flags/{flag}/draft`                       |
| Test               | a section of the flag page               | `/flags/{flag}/evaluations/create`          |
| History            | `/flags/{flag}/revisions`                | the same, with Recent changes moved here    |

- Each tab is a URL, not client state. A tab can be linked, Back works, and each handler
  loads only what its tab shows.
- `layouts/flag-layout.tsx` sits inside `AppLayout` and holds the key, type, description,
  project and dates, the revision picker, the actions menu (Edit details, Delete flag), the
  tabs and the draft bar. The Review tab shows the number of changes, and hides the draft
  bar.
- `flags::header(&flag)` gives every tab the live revision's number and the draft's number
  and change count.
- New routes: `GET /flags/{flag}/draft` (`flags::draft::show`) and
  `GET /flags/{flag}/evaluations/create` (`flags::evaluations::create`).
- `/flags/{flag}/draft` shows the review, or "Nothing to review" when no draft is open.
- `?view=live` on Overview and Test shows the live revision while a draft is open. Without
  it, they show the draft. From Review and History, the picker opens Overview.
- Redirects: evaluating returns to Test, restoring opens `/draft`, and
  `/revisions/{number}` redirects there for the open draft. Publishing and discarding still
  return to Overview.
- A past revision keeps its URL and sits under the History tab.
- `recent_events` moves from the flag page's props to History's.
- Roles keep today's rules: viewers get states instead of switches, with no Add, Edit, Save
  or Discard.
- Ten test assertions name the flag, revision or rule pages. The ones this step moves change
  first.

## Acceptance criteria

- [ ] Each tab opens from its URL, with the same header
- [ ] With no draft, Review says there's nothing to review and links to Overview
- [ ] `?view=live` is read-only while a draft is open, and Test evaluates the revision shown
- [ ] The open draft's old URL redirects to `/draft`, and a past revision's still opens
- [ ] Publish, discard, restore and delete work from their new places
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark, as a viewer, an
      editor and an admin
- [ ] All seven gates pass
- [ ] The specs are updated to as-built
