# Plan: List, create, edit and delete saved groups at /saved-groups

CQR-251. Planned 2026-12-10. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 5 hours. It copies `/projects` (CQR-241) and adds the ID box,
the shared condition editor and "Used by".

## What changes

| Area        | Today                          | After this cycle                                              |
|-------------|--------------------------------|---------------------------------------------------------------|
| Routes      | None for groups                | Six under `/saved-groups`, behind sign-in                     |
| Pages       | None                           | `SavedGroups/Index`, `Create` and `Edit`                      |
| Rule form   | Condition rows inside it       | Rows in `components/condition-editor.tsx`, shared             |
| Sidebar     | Projects, then Environments    | Saved groups between them                                     |
| Audit log   | Seven subject types            | `saved_group` too, linking to the group's page                |
| `auth.can`  | Six abilities                  | `manage_saved_groups`, editors and admins                     |

## Approach

### 1. Input and validation

`src/http/handlers/saved_groups.rs`:

- `NewSavedGroup`, authorized by `SavedGroupPolicy::create`:
  - `key`: the project key's rules (required, at most 64, lowercase slug starting with
    a letter, unique), with only `create` reserved, since it's the form's URL.
  - `name` required, at most 100; `description` at most 1,000.
  - `kind: GroupKind`, required.
  - `attribute`, the rule attribute's rules, required when `kind` is `ids`.
  - `ids: Option<String>`, the textarea's text.
  - `conditions: Vec<NewCondition>`, at most 20: the rule form's own input type,
    `pub` in `rules.rs` already, so a group's conditions get the same messages.
- `EditSavedGroup`, authorized by `SavedGroupPolicy::update`: `name`, `description`,
  `attribute`, `ids` and `conditions`. No `key` or `kind` field, so neither can
  change; the handler reads the kind from the stored group.
- One function, `members(kind, attribute, ids, conditions)`, turns the input into what
  to save and does the checks the rules can't, with `invalid!`:
  - An ID list splits on newlines and commas, trims, drops blanks and repeats, keeping
    the first order. None left is "Enter at least one ID."; more than 10,000 is "Enter
    at most 10,000 IDs. This list has 10,001." Each ID is at most 255 characters, as a
    rule value is.
  - A condition group needs at least one condition: "Add at least one condition." An
    empty one would match everyone.
  - The other kind's list is saved empty, and a condition group keeps `attribute` at
    `id`.

### 2. "Used by"

`SavedGroup::uses()` in the model: one query over `targeting_rules`, joined to
`flag_environments`, `flag_revisions`, `flags` and `environments`, for rules in a live
revision (`flags.published_revision_id = flag_revisions.id`) or an open draft
(`status = 'draft'`) whose `conditions` hold one with a group operator and the group's
key as its value, through `json_contains` with `{"operator": …, "values": [key]}`,
once per operator. A rule with `country in ["beta-testers"]` isn't a use. It returns
`GroupUse { flag, environment, live, draft }`, one per flag and environment, by flag key
then environment id.

No `Operator` names a group until CQR-252, so nothing in the app can save such a rule
yet. The tests write the condition JSON straight into `targeting_rules`, and nothing in
them loads those rules as models. CQR-252 adds the operators and the query stays.

### 3. The handler

- `index`: every group by name, as `GroupSummary`: id, key, name, description, kind,
  attribute, `id_count` and `condition_count`. The IDs stay on the server: a page of
  groups could otherwise carry tens of thousands. CQR-253's rule form reuses the type.
- `create`: authorizes, renders the form.
- `store`: creates and records `saved_group.created` with `{"kind": …}`, in one
  transaction, then goes to the list.
- `edit`: open to every role, as the design page says; viewers get it read-only. The
  group with its IDs and conditions, and `uses`.
- `update`: saves and records `saved_group.updated` when something changed: `name`,
  `description` and `attribute` as from and to, `conditions` as from and to, and the
  IDs as `{"added": n, "removed": m}` rather than two lists of up to 10,000.
  `audit::Changes` gains `insert` for that one.
- `destroy`: refuses with an `invalid!` on `saved_group` while `uses()` isn't empty,
  naming them; otherwise records `saved_group.deleted` and deletes.

Routes in `web.rs` behind `Authenticate`, beside `/projects`. `SavedGroup` joins
`audited!` as `saved_group`, labelled by key. The audit log links an existing group's
events to `/saved-groups/{key}/edit`, for every role. `HandleInertiaRequests` shares
`manage_saved_groups` from `SavedGroupPolicy::create`.

### 4. Pages

- `lib/saved-groups.ts`: `idsFromText`, the server's split, for the live count, and
  `groupSize`: "1 ID", "5 IDs", "1,204 IDs", "1 condition", "2 conditions". Vitest
  tables for both.
- `components/condition-editor.tsx`: `ConditionEditor`, the rows with Add condition,
  and `useConditionRows`, the state and the list to send. `TargetingRuleForm` uses
  both and loses its own copy; the rule form looks and posts as before.
- `SavedGroups/Index`: "Saved groups", Create group for editors, a table of name, key,
  kind ("ID list, on `id`" or "Conditions") and size, each row opening the edit page.
  An empty state names both kinds.
- `SavedGroups/Create`: key, name, description, a kind select, then the kind's fields:
  attribute and the ID box with its count ("5 IDs after removing repeats · up to
  10,000", red past the limit), or the condition editor.
- `SavedGroups/Edit`: the same fields with key and kind read-only, and for viewers every
  field read-only with no buttons. "Used by" lists each flag and environment with Live
  and Draft badges, linking to the flag. Delete opens a dialog: with uses, it lists them
  and only closes; without, it confirms. A refused delete's error shows above the form.
- Sidebar: Saved groups after Projects, with a user-group icon.
- `lib/audit-events.ts`: `saved_group` in `subjectTypes` and the nouns, so the three
  events read "Ana Souza edited saved group `beta-testers`". Three Vitest rows.

## Tests

| File                     | Test                                                                 |
|--------------------------|----------------------------------------------------------------------|
| `tests/saved_groups.rs`  | Guests go to `/login` from every route, and nothing changes          |
| `tests/saved_groups.rs`  | The list is by name with counts and no IDs, for a viewer too         |
| `tests/saved_groups.rs`  | Creating an ID group trims and de-duplicates pasted IDs, and records `saved_group.created` |
| `tests/saved_groups.rs`  | Creating a condition group saves its conditions and no IDs           |
| `tests/saved_groups.rs`  | Bad keys, names, kinds, attributes, empty lists, 10,001 IDs and bad conditions are field errors |
| `tests/saved_groups.rs`  | Viewers get 403 from the form and every write; editors write         |
| `tests/saved_groups.rs`  | The edit page sends the group and its uses, to viewers too           |
| `tests/saved_groups.rs`  | Updating keeps the key and kind and records what changed, IDs as counts |
| `tests/saved_groups.rs`  | Used by lists live and draft rules, not discarded or old ones, nor a plain `in` with the key |
| `tests/saved_groups.rs`  | Delete is refused while used, naming the uses, and records `saved_group.deleted` once free |
| `tests/roles.rs`         | `manage_saved_groups` per role and for a guest                       |
| `tests/audit_log.rs`     | An existing group's events link to its page                          |
| `saved-groups.test.ts`   | `idsFromText` and `groupSize`                                         |
| `audit-events.test.ts`   | The three saved group actions                                        |

## Risks

- **`json_contains` with an object inside an array.** The docs say PostgreSQL matches
  partial objects. If the builder won't take a list of objects, the query uses
  `db::raw!("conditions @> {pattern}::jsonb")`.
- **Writing JSON through `values!`.** The tests' raw update binds a `serde_json::Value`
  into a `jsonb` column. If it binds as text, the update casts it.
