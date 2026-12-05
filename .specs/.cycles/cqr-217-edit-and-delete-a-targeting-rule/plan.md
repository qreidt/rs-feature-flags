# Plan: Edit and delete a targeting rule

CQR-217. Planned 2026-12-05. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small to medium, about 2.5 hours. The form exists since CQR-216. The new part
is checking that a rule bound by id belongs to the flag and environment in the URL.

## What changes

| Area      | Today                                  | After this cycle                                                     |
|-----------|----------------------------------------|----------------------------------------------------------------------|
| Handlers  | `rules::{create, store}`               | Plus `rules::{edit, update, destroy}`                                |
| Routes    | `.../rules/create`, `POST .../rules`   | Plus `GET .../rules/{targeting_rule}/edit`, `PUT` and `DELETE .../rules/{targeting_rule}` |
| Pages     | `Flags/Rules/Create`                   | Plus `Flags/Rules/Edit`, with a delete dialog                        |
| Flag page | Rules as sentences                     | Each rule has an "Edit" link                                         |

## Approach

### 1. Routes

```rust
route.get("/flags/{flag}/environments/{environment}/rules/{targeting_rule}/edit", flags::environments::rules::edit);
route.put("/flags/{flag}/environments/{environment}/rules/{targeting_rule}", flags::environments::rules::update);
route.delete("/flags/{flag}/environments/{environment}/rules/{targeting_rule}", flags::environments::rules::destroy);
```

The parameter is `{targeting_rule}`, not the ticket's `{rule}`: the framework binds a
model from the parameter named after its struct in snake case. The URLs are the
ticket's.

### 2. Ownership

A rule binds by id alone, so `/flags/a/environments/b/rules/7` would load rule 7
whatever flag and environment it belongs to. Each of the three handlers calls:

```rust
/// A rule binds by id alone, so the URL's flag and environment must be checked against it.
async fn ensure_rule_of(flag: &Flag, environment: &Environment, rule: &TargetingRule) -> laravel::Result<()> {
    let owned = FlagEnvironment::query()
        .filter(
            FlagEnvironment::id.eq(rule.flag_environment_id)
                & FlagEnvironment::flag_id.eq(flag.id)
                & FlagEnvironment::environment_id.eq(environment.id),
        )
        .exists()
        .await?;

    laravel::abort_unless(owned, 404)
}
```

The framework's `scope_bindings` checks a child against the one parameter before it
only, here the environment, so it can't check the flag too. A rule belongs to a row,
not to either model directly.

On `update`, `Valid<NewTargetingRule>` runs before the handler body, so a foreign rule
with an invalid body gets validation errors rather than a 404. The errors are about the
submitted body only, so nothing about the other rule shows.

### 3. Handlers

- `edit(flag, environment, rule)`: the ownership check, then renders `Flags/Rules/Edit`
  with `flag`, `environment` and `rule`.
- `update(flag, environment, mut rule, Valid(input))`: the same `NewTargetingRule` as
  `store`, so validation matches CQR-216 by construction. The ownership check, the
  value parsed as `store` does, then `update!` on `description`, `conditions` and
  `value`. `position` is untouched. Returns to the flag page.
- `destroy(flag, environment, rule)`: the ownership check, `rule.delete()`, back to
  the flag page. The other rules keep their positions, so a gap is left. Rules order by
  `position`, so a gap changes nothing.
- The value parsing moves into a small function shared by `store` and `update`.

### 4. The edit page

`resources/js/pages/Flags/Rules/Edit.tsx`:

- Back link to the flag, then a heading row: "Edit rule" and an outline Delete button.
- A line naming the flag and environment.
- `TargetingRuleForm` with `method="put"`, the rule's URL, `submitLabel="Save changes"`
  and `rule`, which fills the rows, description and serve value.
- Delete opens a Catalyst `Dialog`: "Delete this rule?", then "Users it matches fall
  through to the next rule, or to the default value. This can't be undone." A red
  "Delete rule" sends `router.delete`, as `DeleteFlag` does.

### 5. Links on the flag page

Each rule's line on `Flags/Show` ends with a plain "Edit" button linking to the form,
with the accessible name "Edit rule N". CQR-218 adds its move buttons beside it.

### 6. Tests

In `tests/targeting_rules.rs`:

| Test                                              | Checks                                                       |
|---------------------------------------------------|--------------------------------------------------------------|
| The edit form shows the rule                      | `Flags/Rules/Edit` with the flag, environment and rule      |
| Guests are sent to sign in                        | `GET`, `PUT` and `DELETE`: `/login`, rule unchanged          |
| Another flag's or environment's rule is not found | 404 on all three, for a rule of another flag, of another environment, and an unknown id; rule unchanged |
| Saving changes keeps the position                 | Rules at 1, 2, 3; the second's description, conditions and value change, its position stays 2 |
| Saving can clear the description                  | A blank description saves as `null`                          |
| Editing validates like adding                     | Blank attribute, `in` with none, a numeric operator with text and a value that doesn't fit, at once; rule unchanged |
| Deleting removes only that rule                   | Rules at 1, 2, 3 and one in another environment; deleting 2 leaves 1 and 3 at their positions and the other environment's rule |

## Risks

- **`abort_unless`'s return type.** If it isn't a `laravel::Result<()>`, the helper
  ends with `?` and `Ok(())`.
- **`update!` with a `Json` field.** `store` builds `conditions` as `Json(...)` for
  `create!`. If `update!` wants another shape, the compiler says so.
