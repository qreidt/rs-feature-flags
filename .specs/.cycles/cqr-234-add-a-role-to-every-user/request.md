# Request: Add a role to every user

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-234](https://linear.app/cqr/issue/CQR-234/add-a-role-to-every-user), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 1 of 10 for feature 7, Projects and roles. Created 2026-12-07. |
| **Branch**       | `feat/add-a-role-to-every-user`, cut from `main` at `1959743`. The PR targets `main`. |
| **User framing** | "Based on the artifact https://claude.ai/artifact/YLTcGqkmvYqBpLJ4Pgn55f I want you to start implementing each one of issues for this item. For each of them: 1. Create a cycle with plan.md and tasks.md 2. Start implementing each task inside the cycle. remember to commit after finishing after each of them 3. Create a PR pointing to the branch from the issue before it. If it's the first issue, just point to main" |
| **Type**         | Feature. A migration, an enum column, two helpers on `User`, a shared prop and seed data. No new page. |
| **Size**         | Small. The ticket estimates 2 hours.                                                                                                             |
| **Blocked by**   | Nothing. v1 · Core is merged into `main`.                                                                                                       |
| **Blocks**       | [CQR-235](https://linear.app/cqr/issue/CQR-235/make-viewers-read-only).                                                                          |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/YLTcGqkmvYqBpLJ4Pgn55f |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

Every signed-in user can change everything. A team can't let someone read flags without
also letting them turn production off.

## Requested change

Each user is a viewer, an editor or an admin. This step stores the role and shares it
with every page. Step 2, CQR-235, enforces it.

Files from the ticket: the migration, `src/models/user.rs`,
`src/http/middleware/handle_inertia_requests.rs`, `database/seeders/mod.rs`,
`resources/js/types/index.ts` and `tests/users.rs`.

## Decisions (from the ticket)

1. A forward migration adds `role` to `users`, a string defaulting to `viewer`, so a user
   created later without a role can't change anything.
2. The migration sets every existing user to `admin`. In v1 every user could change
   everything, so nobody loses access.
3. `Role` is an enum column stored snake_case (`viewer`, `editor`, `admin`) and derives
   `Enum` like `Operator`, so an input field accepts only those names.
4. `User::can_edit()` is true for editors and admins, and `User::is_admin()` for admins.
   Step 2's policies use them.
5. `HandleInertiaRequests` adds `role` to `auth.user`.
6. `UserFactory` makes admins by default, with `editor()` and `viewer()` states. Existing
   tests sign in as factory users and change things, so they keep passing once step 2
   enforces roles.
7. The `database` seeder keeps `test@example.com` as an admin and adds
   `editor@example.com` and `viewer@example.com`, password `password`, for checking each
   role locally.

## Acceptance criteria

- [ ] Existing users are admins after the migration, and a user created without a role
      is a viewer
- [ ] `role` saves and loads as `viewer`, `editor` or `admin`, and any other value fails
- [ ] Every page's `auth.user` carries the role
- [ ] The seeder creates one user per role
- [ ] All seven gates pass
