# Request: Add the projects table and Project model

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-240](https://linear.app/cqr/issue/CQR-240/add-the-projects-table-and-project-model), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 7 of 10 for feature 7, Projects and roles. Created 2026-12-07. |
| **Branch**       | `feat/add-the-projects-table`, cut from `feat/accept-an-invitation` at `da2ec55`. The PR targets that branch, stacked on #37. |
| **User framing** | Same request as [CQR-234](../cqr-234-add-a-role-to-every-user/request.md): one cycle per feature 7 ticket, a commit per task, and a PR against the previous ticket's branch. |
| **Type**         | Data. Two migrations, a model with a factory, a relationship on `Flag`, and seed data. No page changes. |
| **Size**         | Small. The ticket estimates 2 hours.                                                                                                             |
| **Blocked by**   | [CQR-239](https://linear.app/cqr/issue/CQR-239/accept-an-invitation-and-set-a-password), in review as PR #37.                                   |
| **Blocks**       | [CQR-241](https://linear.app/cqr/issue/CQR-241), the `/projects` pages.                                                                          |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/YLTcGqkmvYqBpLJ4Pgn55f |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

Flags sit in one flat list. Nothing groups the ones that belong together, so an app
downloads every flag, and nobody can tell checkout's flags from onboarding's.

## Requested change

A project groups related flags, such as everything for checkout. Step 8 lets admins
manage projects, step 9 puts flags in them, and step 10 limits an SDK connection or API
key to one project.

## Decisions (from the ticket)

1. `projects`: `id`, `key` (unique, at most 64 characters, fixed once created, like an
   environment's), `name` (at most 100 characters), `description` (nullable text) and
   timestamps. Bound by key with `#[model(route_key = "key")]`.
2. A forward migration adds `project_id` to `flags`: nullable, a foreign key with no
   cascade. A flag without a project shows as "No project", and every existing flag
   starts there.
3. A project that still has flags can't be deleted. Step 8's page asks to move or delete
   them first, and the foreign key refuses it anyway.
4. `Project` has `#[has_many] flags`, and `Flag` has `#[belongs_to] project`. Unloaded,
   neither shows in JSON.
5. `ProjectFactory` makes a unique slug key and a name. A `projects` seeder adds
   `checkout`, and the `flags` seeder puts `checkout-redesign` in it when the project
   exists, so `laravel db:seed flags` still works alone.

The design page adds the seeded project's description, "Cart, payment and order pages",
and its name, "Checkout".

Files from the ticket: the two migrations, `src/models/project.rs`, `flag.rs` and
`mod.rs`, `database/seeders/mod.rs` and `tests/projects.rs`.

## Acceptance criteria

- [ ] Project keys are unique
- [ ] A flag may have no project
- [ ] Deleting a project that has flags fails, and deleting an empty one works
- [ ] The seeder puts `checkout-redesign` in `checkout`
- [ ] `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass
