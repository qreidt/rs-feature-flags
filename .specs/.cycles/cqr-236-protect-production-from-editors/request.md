# Request: Protect production from editors

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-236](https://linear.app/cqr/issue/CQR-236/protect-production-from-editors), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 3 of 10 for feature 7, Projects and roles. Created 2026-12-07. |
| **Branch**       | `feat/protect-production-from-editors`, cut from `feat/make-viewers-read-only` at `6dc0ebc`. The PR targets that branch, stacked on #33. |
| **User framing** | Same request as [CQR-234](../cqr-234-add-a-role-to-every-user/request.md): one cycle per feature 7 ticket, a commit per task, and a PR against the previous ticket's branch. |
| **Type**         | Feature. A column, a policy ability, its checks on the flag page's writes, and the pages that show it. |
| **Size**         | Small to medium. The ticket estimates 4 hours.                                                                                                   |
| **Blocked by**   | [CQR-235](https://linear.app/cqr/issue/CQR-235/make-viewers-read-only), in review as PR #33.                                                    |
| **Blocks**       | [CQR-237](https://linear.app/cqr/issue/CQR-237), and feature 8's CQR-245.                                                                        |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/YLTcGqkmvYqBpLJ4Pgn55f |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

Since CQR-235 an editor can change any flag in any environment, production included.

## Requested change

An admin can mark an environment protected. Only admins then change a flag's switch,
rules, order or rollouts there. The seeder protects `production`.

## Decisions (from the ticket)

1. A forward migration adds `protected` to `environments`, a boolean defaulting to
   false.
2. Admins set it with a "Protected" switch on the environment create and edit forms. The
   environments list shows a lock badge on protected ones.
3. The seeder marks `production` protected. The migration leaves existing environments
   unprotected: it can't know which one is production, so an admin turns it on.
4. `FlagPolicy::update_environment(user, flag, environment)` lets editors through only
   when the environment isn't protected. Switch, rule, move and rollout writes check it
   instead of `FlagPolicy::update`.
5. On the flag page, an editor sees "Only admins can change {environment}" with a lock
   icon where a protected environment's controls would be.
6. Feature 8 moves these writes into drafts. Its step 2 lets editors draft changes to a
   protected environment, and its step 3 leaves publishing them to admins.

Files from the ticket: the migration, `environment.rs` and `flag.rs`, the environment
handlers and those under `flags/environments/`, the seeder, the environment pages and
`Flags/Show.tsx`, and `tests/environments.rs` and `tests/roles.rs`.

## Acceptance criteria

- [ ] An admin marks an environment protected, and an editor gets a 403 trying
- [ ] An editor gets a 403 for a switch, rule, move or rollout write in a protected
      environment, and succeeds in an unprotected one
- [ ] An admin changes both
- [ ] The flag page shows an editor the lock message instead of a protected
      environment's controls
- [ ] The seeder protects `production` only
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark
- [ ] All seven gates pass
