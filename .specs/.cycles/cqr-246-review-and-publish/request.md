# Request: Review and publish a draft

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-246](https://linear.app/cqr/issue/CQR-246/review-and-publish-a-draft), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 3 of 6 for feature 8, Revisions and audit log. Created 2026-12-07. |
| **Branch**       | `feat/review-and-publish`, cut from `feat/send-changes-to-drafts` at `52b3cc2`. The PR targets that branch, stacked on #44.                      |
| **User framing** | "Start implementing each one of issues for this item. For each of them: create a cycle with plan.md and tasks.md, start implementing each task inside the cycle, commit after each of them, create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. A review page for a revision, and Publish with its admin rule.                                                                          |
| **Size**         | Medium. The ticket estimates 6 hours.                                                                                                            |
| **Blocked by**   | [CQR-245](https://linear.app/cqr/issue/CQR-245/send-every-flag-change-to-a-draft), PR #44.                                                     |
| **Blocks**       | [CQR-247](https://linear.app/cqr/issue/CQR-247/browse-past-revisions-and-restore-one), the history and Restore.                                 |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/PckJDq6KoTzApU7QkXrinJ |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

Before publishing, an editor sees exactly what will change for apps in each
environment, then publishes it with a note.

## Decisions (from the ticket)

1. `/flags/{flag}/revisions/{number}` compares a revision with the live one: the
   default value, each environment's switch, and its rules added, removed, edited
   (matched by `origin_id`), moved, or with a new rollout percentage. Unchanged
   environments collapse to one line.
2. `revisions::diff(from, to)` is a pure function in `src/actions/revisions.rs`, with
   its own unit tests. Step 4 and feature 11 reuse it.
3. Publish takes an optional comment. In one transaction it sets the draft to
   `published` with `published_by` and `published_at`, points the flag at it, copies
   its default value to the flag, and bumps the SDK payload version once.
4. Editors publish drafts that change only unprotected environments. A draft that
   changes a protected environment needs an admin: an editor sees Publish disabled with
   "An admin has to publish changes to {environment}", and the server refuses it with
   a 403.
5. A draft with no changes can't be published. The page says there's nothing to
   publish and offers Discard.
6. Publishing is its own sub-resource: `flags::revisions::show` for the page,
   `flags::revisions::publications::store` for Publish.
7. After publishing, the flag page opens on the live tab with "Published revision 5".

Files from the ticket: `src/actions/revisions.rs` and `mod.rs`,
`flags/revisions.rs` and `flags/revisions/publications.rs`, `src/models/flag.rs` (the
publish policy), `src/routes/web.rs`, `Flags/Revisions/Show.tsx`, and
`tests/flag_revisions.rs` and `tests/revision_diff.rs`.

## Acceptance criteria

- [ ] The review page lists each kind of change and shows unchanged environments as unchanged
- [ ] Publishing makes the draft live in the payload, in `POST /api/evaluations` and on the flag page
- [ ] The payload version bumps once per publish
- [ ] An editor can't publish a draft that changes a protected environment, and an admin can
- [ ] An empty draft can't be published
- [ ] `diff` has a unit test for each kind of change
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark
- [ ] All seven gates pass
