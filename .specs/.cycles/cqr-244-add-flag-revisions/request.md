# Request: Add flag revisions and read live state from the published one

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-244](https://linear.app/cqr/issue/CQR-244/add-flag-revisions-and-read-live-state-from-the-published-one), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 1 of 6 for feature 8, Revisions and audit log. Created 2026-12-07. |
| **Branch**       | `feat/add-flag-revisions`, cut from `feat/scope-connections-and-keys` at `ca0c51d`. The PR targets that branch, stacked on #41, since feature 7's PRs aren't merged and steps 2 and 5 build on them. |
| **User framing** | "Start implementing each one of issues for this item. For each of them: create a cycle with plan.md and tasks.md, start implementing each task inside the cycle, commit after each of them, create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. Two migrations with a backfill, a new model, and every live read moved onto it. No visible change.                                     |
| **Size**         | Medium. The ticket estimates 5 hours.                                                                                                            |
| **Blocked by**   | Nothing in Linear. In code, it sits on feature 7, PRs #32 to #41.                                                                                |
| **Blocks**       | [CQR-245](https://linear.app/cqr/issue/CQR-245/send-every-flag-change-to-a-draft), which sends changes to drafts.                              |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/PckJDq6KoTzApU7QkXrinJ |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

Each flag's switches, rules and default value belong to a numbered revision, and the
flag's published revision is what apps and the admin read. Nothing changes for users
yet. Step 2 starts sending changes to drafts.

## Decisions (from the ticket)

1. `flag_revisions`: `id`, `flag_id` (cascade on delete), `number` (from 1, unique per
   flag), `status` (`draft`, `published` or `discarded`), `default_value` (`jsonb`),
   `comment` (nullable text), `created_by` and `published_by` (nullable foreign keys
   to `users`, null on delete), `published_at` (nullable) and timestamps.
2. `flags.published_revision_id` points at the live revision. Older published
   revisions keep the `published` status; the pointer says which one is live.
3. `flag_environments` gains `flag_revision_id`, cascade on delete, and its unique
   index moves from `(flag_id, environment_id)` to `(flag_revision_id,
   environment_id)`. Each revision owns a full copy of the switches and rules.
4. `targeting_rules` gains `origin_id`: the id of the first rule in a chain of copies,
   or the rule's own id when it's new.
5. Payloads, `POST /api/evaluations` and Test attributes report a rule's `origin_id`
   as its id.
6. The migration backfills revision 1, published, for every flag, with its current
   default value and rows, and sets each rule's `origin_id` to its id. Payloads come
   out the same as before it.
7. `flags.default_value` stays, as a copy of the live revision's value. Publishing
   keeps it in step.
8. Creating a flag creates its revision 1, published, with the form's default value.
9. Every read of live state goes through the published revision: `flag_definitions`,
   the flag page, the flags list's environment badges, Test attributes and
   `POST /api/evaluations`. Rows of other revisions are invisible to them.
10. Factories create a flag with its published revision, so existing tests keep their
    setup.

Files from the ticket: two migrations, `flag_revision.rs`, `flag.rs`,
`flag_environment.rs`, `targeting_rule.rs` and `models/mod.rs`,
`src/actions/flag_definitions.rs`, `src/http/handlers/flags.rs` and the handlers
under `src/http/handlers/flags/`, and `tests/flag_revisions.rs`.

## Acceptance criteria

- [ ] After the migration every flag has a published revision 1 with its switches, rules and default value, and the seeded payloads equal their pre-migration JSON
- [ ] A new flag gets revision 1, published
- [ ] Rows in a non-live revision change no payload, flag page, list badge or evaluation
- [ ] Rule ids in payloads and evaluations are `origin_id`s
- [ ] Existing tests pass with the updated factories
- [ ] All seven gates pass
