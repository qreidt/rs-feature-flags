# Request: Browse past revisions and restore one

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-247](https://linear.app/cqr/issue/CQR-247/browse-past-revisions-and-restore-one), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 4 of 6 for feature 8, Revisions and audit log. Created 2026-12-07. |
| **Branch**       | `feat/history-and-restore`, cut from `feat/review-and-publish` at `99e6e34`. The PR targets that branch, stacked on #45.                         |
| **User framing** | "Start implementing each one of issues for this item. For each of them: create a cycle with plan.md and tasks.md, start implementing each task inside the cycle, commit after each of them, create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. A history page, a past revision's read-only review, and Restore.                                                                        |
| **Size**         | Small to medium. The ticket estimates 4 hours.                                                                                                   |
| **Blocked by**   | [CQR-246](https://linear.app/cqr/issue/CQR-246/review-and-publish-a-draft), PR #45.                                                            |
| **Blocks**       | [CQR-248](https://linear.app/cqr/issue/CQR-248/record-every-admin-change-in-an-audit-log), which records restores among its events.             |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/PckJDq6KoTzApU7QkXrinJ |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

Anyone can see how a flag got to where it is, and an editor can bring back an earlier
version when a change goes wrong.

## Decisions (from the ticket)

1. `/flags/{flag}/revisions` lists revisions newest first: number, a status badge
   (Live, Draft, Published or Discarded), who made it and who published it, when, the
   comment, and a one-line summary from `revisions::diff`, such as "production: 2 rules
   changed".
2. Each row opens step 3's page. For anything but the open draft it's read-only and
   compares the revision with the one published before it.
3. "Restore this revision" on a past published revision opens a draft copied from it,
   `origin_id`s included, and goes to its review page. With a draft already open, the
   button is replaced by "Discard the open draft first".
4. Restoring never publishes on its own: the restored draft goes through review like
   any other.
5. The flag page shows the live revision's number, linking to the history.
6. Restoring is its own sub-resource: `flags::revisions::restorations::store`.

Files from the ticket: `flags/revisions.rs` and `flags/revisions/restorations.rs`,
`src/routes/web.rs`, `Flags/Revisions/Index.tsx`, `Flags/Revisions/Show.tsx` and
`Flags/Show.tsx`, and `tests/flag_revisions.rs`.

## Acceptance criteria

- [ ] The history lists every revision with its status, people, date, comment and summary
- [ ] A past revision's page is read-only and compares it with the revision before it
- [ ] Restoring opens a draft equal to that revision, and publishing it makes apps see that revision's state again
- [ ] Restore is unavailable while a draft is open, and viewers can't restore
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark
- [ ] All seven gates pass
