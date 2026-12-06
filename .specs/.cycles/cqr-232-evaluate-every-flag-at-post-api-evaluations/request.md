# Request: Evaluate every flag at POST /api/evaluations

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-232](https://linear.app/cqr/issue/CQR-232/evaluate-every-flag-at-post-apievaluations), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 3 of 3 for feature 6, Server-side evaluation API. Created 2026-12-05. |
| **Branch**       | `feat/evaluate-every-flag-at-post-api-evaluations`, cut from `feat/list-create-and-delete-api-keys` at `6251ebf`. The PR targets that branch, stacked on #30. |
| **User framing** | "Start implementing each one of them. For each of them: 1. Create a cycle with plan.md and tasks.md 2. Start implementing each task inside the cycle. remember to commit after finishing after each of them 3. Create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. A request guard, a JSON endpoint in the `api` group, and a `curl` example on the key list.                                              |
| **Size**         | Medium. The ticket estimates 4 hours.                                                                                                            |
| **Blocked by**   | [CQR-228](https://linear.app/cqr/issue/CQR-228/list-create-and-delete-api-keys-at-api-keys), in review as PR #30, and [CQR-229](https://linear.app/cqr/issue/CQR-229/serve-an-environments-flags-at-get-apisdkclient-key), in review as PR #25, for `flag_definitions::for_environment`. Both are below this branch in the stack. |
| **Blocks**       | Nothing. This closes feature 6.                                                                                                                  |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page shows the request, the response and the callout: https://claude.ai/artifact/LWvGkaUHB8PxsC1EMkZVkZ |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

A backend holds an API key since CQR-228, but there's nothing to call with it. To get a
flag's value, it would have to load the SDK payload and evaluate flags itself.

## Request and response (from the ticket)

```http
POST /api/evaluations
Authorization: Bearer sk_Ab3dE...
Content-Type: application/json

{"attributes": {"id": "u_123", "country": "BR"}}
```

With a development key, against the seeder:

```json
{
  "environment": "development",
  "features": {
    "checkout-redesign": {"value": true, "reason": "rule", "rule_id": 1},
    "max-upload-mb": {"value": null, "reason": "off"},
    "pricing-config": {"value": null, "reason": "off"},
    "welcome-message": {"value": null, "reason": "off"}
  }
}
```

## Requested change

From the ticket's files: `src/http/guards.rs`, `src/http/mod.rs`,
`src/models/api_key.rs`, `src/http/handlers/evaluations.rs`,
`src/http/handlers/mod.rs`, `src/routes/api.rs`,
`resources/js/pages/ApiKeys/Index.tsx` and `tests/api_evaluations.rs`.

## Decisions (from the ticket)

1. The flags come from `flag_definitions::for_environment`, which CQR-229 adds for
   feature 5's SDK payload. Each one goes through `evaluate`, rollouts from feature 4
   included. No second loader.
2. `features` matches the key of the SDK payload, and is sorted by flag key since
   `for_environment` returns a `BTreeMap`.
3. An `ApiKeys` request guard in `src/http/guards.rs`, as in the framework's
   stateless-auth guide: it reads `request.bearer_token()` and calls
   `ApiKey::find_by_secret`. `ApiKey` implements `Authenticatable` by hand, with no
   password, so the handler takes `Authenticated<ApiKey>`.
4. The secret is read from the `Authorization` header only, never from the query
   string, so it stays out of access logs.
5. `attributes` is optional and defaults to `{}`. When present, it must be a JSON
   object.
6. Every flag in the environment is in the response. An off flag has `"value": null`
   and `"reason": "off"`, so a backend can tell an off flag from one that doesn't
   exist. No way to ask for a subset of flags in v1.
7. Errors are JSON whatever the `Accept` header, since backends often call with plain
   `curl`: 401 for a missing, wrong or deleted key, and 422 when `attributes` isn't an
   object. Never a redirect to `/login`.
8. Nothing is stored or logged, same as the admin's test. No cache headers: each
   response depends on the attributes sent.
9. The handler is `evaluations::store` in `src/http/handlers/evaluations.rs`, flat like
   feature 5's `sdk_payloads.rs`.
10. The new-key callout on `/api-keys` gains a copyable `curl` example with the new
    secret.

## Acceptance criteria

- [ ] For the seeded `checkout-redesign`, the API and the flag page's test return the
      same value and reason in every environment
- [ ] A matching rule returns its `rule_id`, an off flag `null` and `off`, and a flag
      with no match its default and `default`
- [ ] A user outside a rollout's percentage gets the next rule or the default, same as
      the flag page's test
- [ ] A staging key sees staging's switches and rules, never production's
- [ ] A missing header, a wrong secret and a deleted key each get a JSON 401, also with
      no `Accept` header
- [ ] `attributes` as an array, a string or a number gets a JSON 422. A body with no
      `attributes` evaluates with `{}`
- [ ] A signed-in admin session with no key gets a 401
- [ ] Checked by hand: the callout's `curl` example returns the seeded flags
- [ ] All seven gates pass

## Out of scope for feature 6

- Rate limiting the API
- A "last used" date on each key
- Asking for a subset of flags
- Keys that span environments (feature 16)
