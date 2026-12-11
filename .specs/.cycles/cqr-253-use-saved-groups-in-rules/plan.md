# Plan: Use saved groups in the rule form and on the flag page

CQR-253. Planned 2026-12-11. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 4 hours. The server already evaluates the four operators
(CQR-252); this cycle lets the form write them and the flag page read them.

## What changes

| Area                 | Today                                        | After this cycle                                          |
|----------------------|----------------------------------------------|-----------------------------------------------------------|
| Rule validation      | A group operator takes one value, any text   | The value names a group of the operator's kind            |
| Condition attribute  | Always required                              | Not read, and saved empty, for the two `matches` operators |
| Rule form props      | `flag`, `environment`, `rule`                | And `saved_groups`, every group as a summary, by name     |
| Flag page props      | `live`, `draft`, …                           | And `saved_groups`, the groups their rules name           |
| Condition editor     | Nine operators, a text value                 | The rule form adds the four, with a group select          |
| Rule sentences       | `` `id` is in group `beta-testers` `` would read as a key | "`id` is in group Beta testers (5 IDs)", linked |

## Approach

### 1. The server

`src/models/targeting_rule.rs`: `Operator::group_kind()` gives the kind a group
operator needs, `GroupKind::Ids` or `GroupKind::Conditions`, and `names_a_group()`
reads it. `reads_attribute()` is false for `matches_group` and `not_matches_group`.

`src/http/handlers/flags/environments/rules.rs`, on `NewCondition`:

- `attribute`: `required` becomes `AttributeRequired`, an implicit rule that reads the
  item's operator, so the two `matches` operators need none. Same message: "The
  attribute field is required." `From<NewCondition>` saves them with an empty attribute,
  whatever was sent.
- `values`: `required` becomes `HasValues`, implicit, saying "Choose a group." for a
  group operator and "Enter at least one value." otherwise.
- `FitsOperator`, after its count check, looks up a group operator's key: "No saved
  group has the key old-testers.", "Choose an ID group." or "Choose a condition group."
  The saved group form reuses `NewCondition` and still refuses the operators itself.
- `create` and `edit` pass `saved_groups`: every group's `GroupSummary`, by name, through
  a new `GroupSummary::all()` that the groups list reads too.
- `flags::show` passes `saved_groups`: the summaries of the groups named by the live and
  draft revisions' rules, through `GroupSummary::named_in(conditions)`.

### 2. The rule form

- TypeScript `Operator` gains the four; `operatorWords` reads "is in group", "is not in
  group", "matches group" and "doesn't match group". `lib/targeting-rules.ts` gains
  `groupKindOf(operator)` and `readsAttribute(operator)`.
- `ConditionEditor` takes optional `groups`. Given them, as the rule form does, the
  operator select offers the four and a group operator's value is a select of the
  groups of its kind, "Choose a group" first. Without them, as the saved group form
  does, the four aren't offered.
- Picking an ID group sets the row's attribute to the group's. The `matches` operators
  hide the attribute field and send it empty; the row keeps what was typed, in case the
  operator changes back.
- Changing between operators of different kinds clears the value, so a country never
  lands in a group select.
- No group of the kind yet: the select is empty and a line says so, linking to
  `/saved-groups` for editors.

### 3. The flag page

- `SentencePart` gains an optional `href`, and `Parts` renders it as a `TextLink`.
- `describeCondition(condition, groups = [])`:
  - "`id` is in group Beta testers (5 IDs)" and "is not in group", with the name linking
    to `/saved-groups/{key}/edit` and the size from `groupSize`.
  - "the user matches group Internal staff" and "doesn't match group", no size.
  - A key with no summary, such as a group deleted after an old revision used it,
    reads as the key in code.
- `RuleSentence` takes `groups`, which `Flags/Show` passes. The review page keeps keys:
  the ticket names the flag page.

## Tests

| File                         | Test                                                                 |
|------------------------------|----------------------------------------------------------------------|
| `tests/targeting_rules.rs`   | Each group operator saves with a group of its kind; the `matches` ones save no attribute |
| `tests/targeting_rules.rs`   | An unknown group, the wrong kind and no group are field errors       |
| `tests/targeting_rules.rs`   | `in_group` still needs an attribute                                  |
| `tests/targeting_rules.rs`   | The add and edit forms list every group by name                      |
| `tests/targeting_rules.rs`   | The flag page's `saved_groups` holds the live and draft rules' groups only |
| `tests/targeting_rules.rs`   | Test attributes on the draft agrees with a group rule added by the form |
| `targeting-rules.test.ts`    | `describeCondition` for the four operators, one and many IDs, and an unknown key |
| Built-in browser             | Add and edit group rules as an editor; the sentences and links; 375 and 1280 px, light and dark |

## Risks

- **Implicit custom rules on list items.** `AttributeRequired` and `HasValues` read the
  item's operator through `field.get`, as `FitsOperator` does. If an implicit rule
  doesn't run on a missing key inside a list item, the tests will show it.
- **Blank strings turning into `null`.** A `matches` row sends an empty attribute, which
  arrives as `null`; `attribute` is an `Option`, so it decodes.
