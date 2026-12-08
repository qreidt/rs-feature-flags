# Request: Make viewers read-only

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-235](https://linear.app/cqr/issue/CQR-235/make-viewers-read-only), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 2 of 10 for feature 7, Projects and roles. Created 2026-12-07. |
| **Branch**       | `feat/make-viewers-read-only`, cut from `feat/add-a-role-to-every-user` at `179cc11`. The PR targets that branch, stacked on #32. |
| **User framing** | Same request as [CQR-234](../cqr-234-add-a-role-to-every-user/request.md): one cycle per feature 7 ticket, a commit per task, and a PR against the previous ticket's branch. |
| **Type**         | Feature. Four policies, an authorization check on every write, a shared prop, and role-aware pages. |
| **Size**         | Medium. The ticket estimates 5 hours.                                                                                                            |
| **Blocked by**   | [CQR-234](https://linear.app/cqr/issue/CQR-234/add-a-role-to-every-user), in review as PR #32.                                                  |
| **Blocks**       | [CQR-236](https://linear.app/cqr/issue/CQR-236/protect-production-from-editors).                                                                 |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/YLTcGqkmvYqBpLJ4Pgn55f |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

CQR-234 stored a role on every user, but nothing reads it. A viewer can still turn
production off.

## Requested change

Viewers see every page but change nothing. Editors manage flags, rules and SDK
connections. Admins also manage environments and API keys. The server enforces it, and
the admin hides what a user can't do.

## Decisions (from the ticket)

1. Who can change what:

   | Area                                        | Viewer | Editor | Admin |
   |---------------------------------------------|--------|--------|-------|
   | Flags, switches, rules, order and rollouts  | no     | yes    | yes   |
   | SDK connections                             | no     | yes    | yes   |
   | Environments                                | no     | no     | yes   |
   | API keys                                    | no     | no     | yes   |
   | Test attributes                             | yes    | yes    | yes   |

2. Test attributes stays open to viewers because it saves nothing.
3. One policy per model, in the model's file, as the framework's authorization guide and
   `AGENTS.md` place them: `FlagPolicy`, `EnvironmentPolicy`, `SdkConnectionPolicy` and
   `ApiKeyPolicy`, each with `create`, `update` and `delete`. Switches, rules, moves and
   rollouts use `FlagPolicy::update`.
4. Every write handler authorizes before it changes anything. A denied request gets the
   framework's 403, which Inertia shows on the `Error` page.
5. `HandleInertiaRequests` shares `auth.can`, one boolean per area: `manage_flags`,
   `manage_environments`, `manage_sdk_connections` and `manage_api_keys`. Pages hide
   create, edit, delete, switch, move and rollout controls the user can't use. A hidden
   button doesn't protect a route, so the handler check comes first.
6. Viewers see each environment's state as a badge, not a disabled switch.
7. Every sidebar link stays for every role. Viewers can read environments and API key
   prefixes, which hold no secret.

Files from the ticket: the four models and `mod.rs`, every write handler under
`src/http/handlers/`, the Inertia middleware, `resources/js/types/index.ts`, the pages
with write controls, and `tests/roles.rs`.

## Acceptance criteria

- [ ] A viewer gets a 403 from every write route: flags, switches, rules, moves,
      rollouts, environments, SDK connections and API keys
- [ ] A viewer can still run Test attributes
- [ ] An editor changes flags, rules and SDK connections, and gets a 403 from
      environment and API key writes
- [ ] An admin can do everything
- [ ] Signed in as each seeded user, no page shows a control that user can't use
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark
- [ ] All seven gates pass
