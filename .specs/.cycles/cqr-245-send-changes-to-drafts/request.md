# Request: Send every flag change to a draft

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-245](https://linear.app/cqr/issue/CQR-245/send-every-flag-change-to-a-draft), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 2 of 6 for feature 8, Revisions and audit log. Created 2026-12-07. |
| **Branch**       | `feat/send-changes-to-drafts`, cut from `feat/add-flag-revisions` at `07026ca`. The PR targets that branch, stacked on #43.                      |
| **User framing** | "Start implementing each one of issues for this item. For each of them: create a cycle with plan.md and tasks.md, start implementing each task inside the cycle, commit after each of them, create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. Every behavior write moves into a shared draft, with a banner, a Live tab and Discard on the flag page.                                 |
| **Size**         | Large. The ticket estimates 8 hours.                                                                                                             |
| **Blocked by**   | [CQR-244](https://linear.app/cqr/issue/CQR-244/add-flag-revisions-and-read-live-state-from-the-published-one), PR #43, and CQR-236, which it relaxes. |
| **Blocks**       | [CQR-246](https://linear.app/cqr/issue/CQR-246/review-and-publish-a-draft), which reviews and publishes the draft.                              |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/PckJDq6KoTzApU7QkXrinJ |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

Changing a switch, a rule, a rule's order or rollout, or a flag's default value no
longer reaches apps at once. It goes into the flag's draft, which step 3 reviews and
publishes.

## Decisions (from the ticket)

1. A flag has at most one open draft, shared by everyone who edits it. With one draft,
   publishing never has to merge two.
2. The first change opens it: a new revision with status `draft`, numbered after the
   newest, copying the published revision's default value, switches and rules. Copied
   rules keep their `origin_id`.
3. A write that names a published rule, from a page loaded before the draft existed,
   changes the draft's copy with the same `origin_id`. A rule already deleted in the
   draft is a 404.
4. Every handler under `flags::environments` writes to the draft, and so does the
   default value in `flags::update`. Key, description and project are labels, not
   behavior, so they still save at once.
5. Draft rows don't bump the SDK payload version, so apps keep their cached payload.
   The `bump_on!` listeners skip rows whose revision isn't live.
6. With a draft open, the flag page shows it under a banner: "Draft revision 5 · 3
   changes · not live yet", with "Review and publish" (step 3) and "Discard". A Live
   tab shows the published revision, read-only.
7. Discard sets the draft to `discarded`, behind a dialog. It stays in the history.
8. Test attributes evaluates whichever tab is open, draft or live.
9. Editors may now change a protected environment in a draft. Publishing that draft is
   left to admins in step 3. This replaces CQR-236's 403 on those writes.
10. Viewers still can't write.

Files from the ticket: `flag_revision.rs` and `flag.rs`, `flags.rs` and the handlers
under `flags/environments/`, `flags/revisions.rs` (discard),
`listeners/sdk_payloads.rs`, `Flags/Show.tsx` and `Flags/Rules/*.tsx`, and
`tests/flag_revisions.rs`, `tests/targeting_rules.rs` and `tests/flag_environments.rs`.
The design page routes Discard as `DELETE /flags/{flag}/revisions/{number}`.

## Acceptance criteria

- [ ] The first change opens a draft holding a copy of the live state, and neither the payload nor `POST /api/evaluations` changes
- [ ] Later changes, by anyone, go to the same draft
- [ ] Editing, moving or deleting a rule from a page loaded before the draft changes its copy in the draft
- [ ] Description, key and project changes still apply at once
- [ ] Discard leaves the live revision untouched, and the next change opens a new draft
- [ ] The flag page shows the draft banner and a Live tab, and Test attributes follows the open tab
- [ ] An editor can change a protected environment in a draft
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark
- [ ] All seven gates pass
