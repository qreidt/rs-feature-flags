# Plan: Add flag revisions and read live state from the published one

CQR-244. Planned 2026-12-09. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 5 hours. Most of it is plumbing: one new table, three columns,
a backfill, and every read that knew `Flag::flag_environments` moving onto the live
revision. The pages look the same afterwards.

## What changes

| Area                      | Today                                  | After this cycle                                                       |
|---------------------------|----------------------------------------|------------------------------------------------------------------------|
| `flag_revisions`          | None                                   | Numbered per flag, with status, default value, comment and people      |
| `flags`                   | Holds the default value                | Plus `published_revision_id`; the default value is a copy of the live revision's |
| `flag_environments`       | Unique on `(flag_id, environment_id)`  | Plus `flag_revision_id`, unique on `(flag_revision_id, environment_id)` |
| `targeting_rules`         | `id` is the rule                       | Plus `origin_id`, the rule's identity across copies                   |
| Creating a flag           | One row                                | Plus revision 1, published                                              |
| Payload, API, Test attributes | A rule's `id`                      | Its `origin_id`, which equals `id` until step 2 copies rules           |
| Flag page and list        | Read `Flag::flag_environments`         | Read the published revision's rows                                     |

## Approach

### 1. Schema

- `create_flag_revisions_table`: the ticket's columns, `created_by` and `published_by`
  as `foreign_id(..).nullable().references("users").null_on_delete()`, as
  `invitations.invited_by` does, and `unique(["flag_id", "number"])`. A partial unique
  index, `flag_revisions_one_draft_per_flag ON flag_revisions (flag_id) WHERE status =
  'draft'`, in raw SQL, so two drafts of one flag can't exist even under a race. Step 2
  relies on it.
- `move_flag_environments_under_revisions`, in one transaction:
  1. `flags.published_revision_id`, nullable, referencing `flag_revisions` with
     `no_action_on_delete`. Nullable because a flag's row is inserted before its first
     revision. No action, checked at the end of the statement, so deleting a flag
     cascades to its revisions without tripping over its own pointer.
  2. `flag_environments.flag_revision_id`, constrained, cascade on delete, nullable
     until the backfill.
  3. `targeting_rules.origin_id`, a nullable unsigned big integer with no foreign key:
     the rule it names may be deleted in a later revision.
  4. Backfill in SQL: revision 1, `published`, per flag, with its `default_value`,
     `published_at` now and nobody's name; point each flag at it; give each row its
     flag's revision; set `origin_id = id`.
  5. `SET NOT NULL` on both new row columns, then `drop_unique(["flag_id",
     "environment_id"])` and `unique(["flag_revision_id", "environment_id"])`.
  6. A `BEFORE INSERT` trigger on `targeting_rules` sets `origin_id` to the new row's
     `id` when the insert leaves it out. PostgreSQL fills `id` from its sequence before
     the trigger runs, so a new rule is its own origin in one statement, with no second
     write and no second payload bump.
- `flag_id` stays on `flag_environments`: a row still knows its flag without a join,
  and the cascade from `flags` still works. It always equals its revision's flag.

### 2. Models

- `src/models/flag_revision.rs`: `FlagRevision` and `RevisionStatus` (`draft`,
  `published`, `discarded`, an `Enum` column stored snake_case, like `Role`).
  `#[belongs_to] flag`, `#[has_many] flag_environments`, and
  `#[belongs_to(foreign_key = "created_by")] creator` and
  `#[belongs_to(foreign_key = "published_by")] publisher`, both
  `BelongsTo<Option<User>>`. No factory: a revision is always made from a flag, and
  tests make extra ones with `create!`.
- `Flag` gains `published_revision_id: Option<u64>`,
  `#[belongs_to(foreign_key = "published_revision_id")] published_revision:
  BelongsTo<Option<FlagRevision>>` and `#[has_many] revisions`. It loses
  `#[has_many] flag_environments`: rows of every revision would come back, which is
  exactly the read this ticket removes.
- `FlagEnvironment` gains `flag_revision_id` and `#[belongs_to] flag_revision`, and
  `#[model(hooks)]` with a `creating` hook: a row created without a revision joins its
  flag's live one. That keeps every existing `create!(FlagEnvironment { flag, .. })`
  and the factory working, and step 2 names the draft explicitly.
- `TargetingRule` gains `#[default] origin_id: u64`, filled by the trigger.

### 3. A new flag's first revision

- `src/actions/revisions.rs`: `create_first(&flag)` inserts revision 1, `published`,
  with the flag's default value and `published_at` now, and points the flag at it.
  Steps 2 to 4 add the draft, diff, publish and restore functions here.
- `src/listeners/flag_revisions.rs`: an `#[listener(at_dispatch)]` on `Created<Flag>`
  calls it, so the insert and its revision commit or roll back together, and every
  `create!`, factory and form gets one.
- The `flags` seeder runs `without_events`, so it calls `create_first` itself.
- `flags::store` runs in `db::transaction`, then names the signed-in user as revision
  1's creator and publisher, for step 4's history.

### 4. Live reads and writes

- `flag_definitions::for_environment` loads `Flag::published_revision`, its rows in the
  environment and their rules: four queries, whatever the number of flags. `definition`
  reports `rule.origin_id` as the rule's id.
- `flags::show` passes `live`, the published revision with its rows and rules, in place
  of `flag.flag_environments`. `flags::index` loads
  `Flag::published_revision.with(FlagRevision::flag_environments)` for the badges.
  `flags::evaluations::store` evaluates the live revision's rows.
- Writes keep landing where apps read, until step 2 moves them to drafts: the toggle's
  `upsert` names the live revision and conflicts on `(flag_revision_id,
  environment_id)`; `rules::store` finds or creates the live revision's row;
  `ensure_rule_of` also checks the row is in the live revision, so another revision's
  rule is a 404; `flags::update` writes the default value to the flag and the live
  revision in one transaction.
- `Flag::live_revision_id()` returns the pointer, or an error naming the flag when it
  has none, which only a quiet insert can cause.

### 5. Frontend

- `types/index.ts`: `RevisionStatus` and `FlagRevision`; `Flag` gains
  `published_revision_id` and an optional `published_revision` and loses
  `flag_environments`; `FlagEnvironment` gains `flag_revision_id`; `TargetingRule`
  gains `origin_id`.
- `Flags/Show` takes `live` and reads its rows. `enabledEnvironmentIds` reads
  `flag.published_revision`. `describeReason` matches `rule_id` against `origin_id`.

## Tests

| File                     | Test                                                          |
|--------------------------|---------------------------------------------------------------|
| `tests/flag_revisions.rs` | A flag saved from the form gets revision 1, published, with its default value, the user as creator and publisher, and the flag points at it |
| `tests/flag_revisions.rs` | A factory flag has its published revision 1, and a row or rule made without a revision joins it |
| `tests/flag_revisions.rs` | Numbers are unique per flag, and a flag can't hold two drafts |
| `tests/flag_revisions.rs` | A new rule is its own origin, and a copy keeps the origin it's given |
| `tests/flag_revisions.rs` | Deleting a flag deletes its revisions, rows and rules        |
| `tests/flag_revisions.rs` | A draft revision's rows and rules change no payload, flag page, list badge, Test attributes or `POST /api/evaluations` |
| `tests/flag_revisions.rs` | With a later revision live, payloads, the API and Test attributes report its rules' origin ids |
| `tests/flag_revisions.rs` | Editing the default value updates the live revision's copy too |
| `tests/sdk_payloads.rs`  | The seeded development payload equals its JSON from before this cycle |
| Existing tests           | Prop paths move from `flag.flag_environments` to `live.flag_environments` and `published_revision.flag_environments` |
| `targeting-rules.test.ts` | `describeReason` numbers a rule by its `origin_id`           |

The backfill can't be a test: tests start from a migrated, empty database. It's
checked by hand on a scratch database seeded and filled at `ca0c51d`, whose three
payloads were saved before this cycle and are compared byte for byte after migrating.

## Risks

- **The trigger and `create!`.** If `create!` doesn't read `origin_id` back from the
  insert, a new rule's model holds 0. The "own origin" test catches it; the fallback is
  `RETURNING` through a reload.
- **The circular foreign key.** Deleting a flag must clear its revisions in the same
  statement. The cascade test catches a refusal; the fallback is `null_on_delete`.
