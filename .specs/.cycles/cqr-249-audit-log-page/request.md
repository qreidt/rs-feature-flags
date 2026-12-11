# Request: Show the audit log at /audit-log

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-249](https://linear.app/cqr/issue/CQR-249/show-the-audit-log-at-audit-log), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 6 of 6 for feature 8, Revisions and audit log. Created 2026-12-07. |
| **Branch**       | `feat/audit-log-page`, cut from `feat/record-audit-events` at `4db6dcb`. The PR targets that branch, stacked on #47.                             |
| **User framing** | "Start implementing each one of issues for this item. For each of them: create a cycle with plan.md and tasks.md, start implementing each task inside the cycle, commit after each of them, create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. A read-only page, a sidebar item, and a section on the flag page.                                                                       |
| **Size**         | Small to medium. The ticket estimates 4 hours.                                                                                                   |
| **Blocked by**   | [CQR-248](https://linear.app/cqr/issue/CQR-248/record-every-admin-change-in-an-audit-log), PR #47.                                             |
| **Blocks**       | Feature 9's CQR-251.                                                                                                                             |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/PckJDq6KoTzApU7QkXrinJ |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

Anyone signed in can answer "who changed this, and when?" from one page, or from the
flag itself.

## Decisions (from the ticket)

1. `/audit-log` is open to every role. Sidebar: Audit log, at the end of the list.
2. Newest first, 50 events per page with the framework's pagination. Each row reads as
   a sentence with its time, such as "Ana published revision 5 of
   `checkout-redesign`: Widen to 25%".
3. Filters for user and subject type, plus `?flag={key}` for one flag, all kept in the
   URL through a `Query` struct.
4. A subject that still exists links to its page. A deleted one shows its label as
   plain text.
5. The flag page gets "Recent changes": its last five events, linking to
   `/audit-log?flag={key}`.
6. The sentences come from one function, `describeEvent`, with a Vitest table covering
   each action.
7. The handler is `audit_events`, with `index` only.

Files from the ticket: `src/http/handlers/audit_events.rs` and `mod.rs`,
`src/http/handlers/flags.rs`, `src/routes/web.rs`, `AuditLog/Index.tsx` and
`Flags/Show.tsx`, `lib/audit-events.ts` and its test, `layouts/app-layout.tsx`, and
`tests/audit_log.rs`.

## Acceptance criteria

- [ ] Every role can read `/audit-log`, and guests are sent to `/login`
- [ ] Events are newest first, 50 per page
- [ ] Each filter, and `?flag=`, narrows the list and survives a reload
- [ ] The flag page shows its last five events and links to the filtered log
- [ ] `describeEvent` has a test row per action
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark
- [ ] All seven gates pass
