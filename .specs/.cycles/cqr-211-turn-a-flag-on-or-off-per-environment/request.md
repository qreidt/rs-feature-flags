# Request: Turn a flag on or off per environment

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-211](https://linear.app/cqr/issue/CQR-211/turn-a-flag-on-or-off-per-environment), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 4 of 5 for feature 2, Environments. Created 2026-12-05. |
| **Branch**       | `feat/turn-a-flag-on-or-off-per-environment`, cut from `feat/edit-and-delete-an-environment` at `f7cd287`. The PR targets that branch.          |
| **User framing** | "Start implementing each one of them. For each of them: create a cycle with plan.md and tasks.md, implement each task and commit after each, and open a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. One table, one model, one handler, one page section.                                                                                    |
| **Size**         | Medium. The ticket estimates 3 hours.                                                                                                            |
| **Blocked by**   | [CQR-210](https://linear.app/cqr/issue/CQR-210), edit and delete an environment, in review as PR #8.                                            |
| **Blocks**       | [CQR-212](https://linear.app/cqr/issue/CQR-212), the environments column in the flags list.                                                     |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page shows them: https://claude.ai/artifact/9FSBaxJSGYe3SuyWFXWMrC |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

Flags and environments both exist, but a flag has no state in any environment.

## Requested change

From the ticket:

- Migration `create_flag_environments_table`: `id`, `flag_id` and `environment_id` (each
  `foreign_id(...).constrained().cascade_on_delete()`), `enabled` (boolean, default
  false), timestamps, and a unique index on (`flag_id`, `environment_id`).
- `src/models/flag_environment.rs`: the `FlagEnvironment` model with `#[belongs_to]`
  flag and environment, and a factory. `Flag` gets `#[has_many] flag_environments`.
- `src/http/handlers/flag_environments.rs`: `update`
  (`PUT /flags/{flag}/environments/{environment}`), behind `Authenticate`, a
  sub-resource as AGENTS.md asks. A `ToggleEnvironment` input with `enabled: bool`. It
  upserts the row and redirects to `/flags/{key}`.
- `flags::show` also passes every environment, oldest first, and the flag's rows.
  `Flags/Show.tsx` gets an Environments section: one row per environment with its key
  and a Catalyst `Switch`. Flipping it sends the PUT with `preserveScroll`. With no
  environments, a line linking to `/environments`.
- The `flags` seeder turns `checkout-redesign` on in `development`.

## Decisions (from the ticket)

1. A flag's state in an environment is a `flag_environments` row, one per flag and
   environment. Feature 3's rules will belong to this row.
2. A missing row means off. The first toggle writes the row with an upsert on
   (`flag_id`, `environment_id`), so creating a flag or an environment writes nothing
   extra.
3. New flags and new environments start off everywhere.
4. Off means the flag is left out of that environment's payload and evaluation results
   (features 5 and 6), so apps fall back to their own default. On means rules first,
   then the flag's default value.
5. Deleting a flag or an environment deletes its rows, through `cascade_on_delete`.

## Acceptance criteria

- [ ] `laravel migrate` creates `flag_environments` with both foreign keys and the
      unique pair index
- [ ] The flag page shows a switch per environment, off when no row exists
- [ ] Flipping a switch saves the state, and it survives a reload
- [ ] Flipping twice leaves one row, not two
- [ ] Turning a flag on in one environment leaves the other environments unchanged
- [ ] Deleting the flag or the environment removes its rows
- [ ] Unknown flag or environment keys return 404
- [ ] Feature tests cover the toggle, the single row, the other environments, both
      cascades and the 404s
- [ ] `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`,
      `npm run types:check`, `npm run check`, `npm test` and `npm run build` pass
