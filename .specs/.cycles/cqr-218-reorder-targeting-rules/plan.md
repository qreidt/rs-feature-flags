# Plan: Reorder targeting rules

CQR-218. Planned 2026-12-05. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small, about 2 hours. One handler with a locked swap, and two buttons per
rule.

## What changes

| Area      | Today                                      | After this cycle                                               |
|-----------|--------------------------------------------|----------------------------------------------------------------|
| Handlers  | `rules::{create, store, edit, update, destroy}` | Plus `rules::position::update`, the app's third level of nesting |
| Routes    | No way to move a rule                      | `PUT .../rules/{targeting_rule}/position`                      |
| Flag page | Each rule ends with "Edit"                 | Move up and Move down before it                                |

## Approach

### 1. Route and module

```rust
route.put(
    "/flags/{flag}/environments/{environment}/rules/{targeting_rule}/position",
    flags::environments::rules::position::update,
);
```

`src/http/handlers/flags/environments/rules/position.rs`, declared with
`pub mod position;` in `rules.rs`. The parameter is `{targeting_rule}` for the reason
CQR-217 found: the framework binds a model from the parameter named after its struct.

### 2. The input

```rust
#[laravel::input]
#[validate(authenticated)]
pub struct MoveRule {
    #[validate(required)]
    pub direction: Direction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Up,
    Down,
}
```

Both live in `position.rs`, since nothing else uses them. `Enum` makes `sideways` an
invalid choice.

### 3. The swap

`update(flag, environment, rule, Valid(input))`:

1. `ensure_rule_of` from `rules.rs`, which a child module can call though it is
   private. A rule of another flag or environment is a 404.
2. In `db::transaction`, read every rule of the rule's row by `position`, then `id`,
   with `lock_for_update`. Moves on the same list then wait for each other, so two
   quick clicks can't both read the old positions and leave two rules at one position.
3. Find the rule in that list, and its neighbor above or below. At either end there is
   none, and nothing changes.
4. Swap the two positions with `update!`. The position index isn't unique, so no
   temporary value is needed.
5. Return to the flag page.

Reading the list rather than looking for `position - 1` handles the gaps a delete
leaves. Positions stay distinct, since a new rule takes the maximum plus 1 and a move
swaps two.

### 4. The buttons

On `Flags/Show`, each rule's line ends with three plain buttons: Move up (`ArrowUpIcon`)
and Move down (`ArrowDownIcon`), named "Move rule N up" and "Move rule N down", then
"Edit". The first rule's Move up and the last rule's Move down are `invisible`, which
hides them from sight, clicks, the tab order and screen readers, and keeps the columns
lined up. A click sends `router.put(url, { direction }, { preserveScroll: true })`.

### 5. Tests

In `tests/targeting_rules.rs`:

| Test                                          | Checks                                                       |
|-----------------------------------------------|--------------------------------------------------------------|
| Moving up swaps with the rule above           | Rules at 1, 2, 3; the third moves up: 1, 3, 2 by id, and the flag page then sends them in that order |
| Moving down swaps with the rule below         | The first moves down: positions 2 and 1, the third untouched |
| Moving past either end changes nothing        | The first up and the last down: positions unchanged, back to the flag page |
| Moving skips a gap                            | Rules at 1 and 4; the second moves up: positions swap        |
| Other environments' rules don't move          | A `staging` rule at 2 stays at 2 when a `development` rule moves |
| Another flag's or environment's rule is not found | 404 for a rule of another flag, of another environment, and an unknown id; positions unchanged |
| The direction must be up or down              | `sideways` and none: invalid on `direction`                  |
| Guests are sent to sign in                    | `/login`, positions unchanged                                |

## Risks

- **`lock_for_update` on a model query.** The docs show it on `db::table`. If the
  model builder lacks it, the list is read through `db::table("targeting_rules")`.
- **`update!` on a list element.** If the macro wants a plain binding, the two rules
  are taken out of the list first.
