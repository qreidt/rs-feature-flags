# Request: List, create and delete API keys at /api-keys

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-228](https://linear.app/cqr/issue/CQR-228/list-create-and-delete-api-keys-at-api-keys), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 2 of 3 for feature 6, Server-side evaluation API. Created 2026-12-05. |
| **Branch**       | `feat/list-create-and-delete-api-keys`, cut from `feat/add-the-api-keys-table-and-api-key-model` at `e77fc81`. The PR targets that branch, stacked on #29. |
| **User framing** | "Start implementing each one of them. For each of them: 1. Create a cycle with plan.md and tasks.md 2. Start implementing each task inside the cycle. remember to commit after finishing after each of them 3. Create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. A resource handler with four actions, two pages, and a flashed secret.                                                                  |
| **Size**         | Medium. The ticket estimates 4 hours.                                                                                                            |
| **Blocked by**   | [CQR-227](https://linear.app/cqr/issue/CQR-227/add-the-api-keys-table-and-apikey-model), in review as PR #29.                                    |
| **Blocks**       | [CQR-232](https://linear.app/cqr/issue/CQR-232/evaluate-every-flag-at-post-apievaluations).                                                      |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page shows the list, the form and the dialog: https://claude.ai/artifact/LWvGkaUHB8PxsC1EMkZVkZ |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

CQR-227 can issue a key, but only from code. An admin has no way to give a backend a
key, see which keys exist, or revoke one. The sidebar's API keys link still shows a 404.

## Requested change

From the ticket:

- `src/http/handlers/api_keys.rs`, registered in `src/http/handlers/mod.rs`.
- Routes in `src/routes/web.rs`, inside the `Authenticate` group.
- `resources/js/pages/ApiKeys/Index.tsx` and `resources/js/pages/ApiKeys/Create.tsx`.
- Tests in `tests/api_keys.rs`.

## Decisions (from the ticket)

1. `/api-keys` lists keys newest first: name, an environment badge, the prefix as
   `sk_Ab3dE…`, and the created date. With no keys, the shared `EmptyState` points to
   the create form.
2. `/api-keys/create` has two fields: name (required, up to 100 characters) and
   environment (a select, required, must exist). Same layout as the flag and
   environment create pages.
3. After saving, the list shows the full secret once, flashed with `inertia::flash`, in
   a callout with a Copy button and "Copy this key now. You won't see it again." A
   reload hides it.
4. Each row has Delete, behind a confirmation dialog that names the key and its
   environment. It takes effect at once: the backend's next request gets a 401.
5. No edit page. To rename a key or move it to another environment, delete it and issue
   another.
6. The handler is `api_keys`, with `index`, `create`, `store` and `destroy`.

## Acceptance criteria

- [ ] Every `/api-keys` route redirects to `/login` when signed out
- [ ] The list shows name, environment and prefix, and the page props never carry a
      secret or a hash
- [ ] Creating a key shows its secret once. The next visit to the list doesn't
- [ ] A missing name, a missing environment and an unknown environment each show a
      field error
- [ ] Deleting a key after confirming removes it, and `find_by_secret` no longer finds
      it
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark
- [ ] All seven gates pass
