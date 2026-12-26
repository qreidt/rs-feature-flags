# Architecture spec

## Stack

| Layer           | Technology                                                       | Version                                      | Status          |
|-----------------|------------------------------------------------------------------|----------------------------------------------|-----------------|
| Backend         | Laravel for Rust, Rust edition 2024                              | `laravel-rust` 0.5.0, features `database-postgres`, `redis`, `sqs` | implemented     |
| Database        | PostgreSQL                                                       | `DB_CONNECTION=postgres`                     | implemented     |
| Sessions, queue | Database drivers                                                 | per `.env.example`                           | implemented     |
| Cache           | Redis, for the payload version, each new payload for a minute, the sign-in limit, locks and the queue's signals | `CACHE_STORE=redis`, Redis 8 in CI | implemented, CQR-283 and CQR-285 |
| Frontend bridge | Inertia v3                                                       | `@inertiajs/react` 3.8                       | implemented     |
| UI              | React, TypeScript (strict)                                       | React 19.3, TypeScript 5.9                   | implemented     |
| Styling         | Tailwind CSS v4 through `@tailwindcss/vite`, theme in `app.css`  | 4.3                                          | implemented     |
| Build           | Vite Plus (`vp dev`, `vp build`, `vp check`)                     | `vite-plus` 1.8                              | implemented     |
| SDK             | `@rs-feature-flags/sdk` in `sdk/`, ESM TypeScript built with `tsc`, no runtime dependencies | 0.4.0 since CQR-286, private, not on npm | implemented, CQR-231 |
| UI kit          | Catalyst, copied into `resources/js/components/catalyst/`, on `@headlessui/react`, `motion`, `clsx` and `@heroicons/react` | 2.2.10, 15.0.1, 2.1.1, 2.2.0. See [admin UI](./features/admin-ui/README.md) | implemented, CQR-196 and CQR-197 |

The project was scaffolded by the laravel-rust installer 0.5.1, per the first commit.

## Repository layout

From `AGENTS.md`:

- `src/app.rs`: application configuration, migrations, auth, routing and middleware.
- `src/routes/`: `web.rs`, `api.rs` and `channels.rs`.
- `src/http/handlers/`: request handlers, one module per resource.
- `src/http/guards.rs`: request guards. `ApiKeys` reads a bearer API key (CQR-232).
- `src/http/middleware/`: middleware, including `HandleInertiaRequests`,
  `count_reader_usage` (dashboard cycle) and `limit_evaluations` (CQR-280).
- `src/models/`: models, with each model's factory and policy in the same file.
- `src/config/`, `src/console/`, `src/events/`, `src/listeners/`. `src/listeners/sdk_payloads.rs`
  keeps the SDK payload's version (CQR-230), and the `PayloadWatch` service and
  `watch-sdk-payloads` tick that prepare the payloads (CQR-285), wake payload streams (CQR-259)
  and look for the cache while it's down (CQR-283).
- `src/evaluation.rs`: what a user gets for a flag, plain values in and out (CQR-214).
- `src/actions/`: work shared by handlers. `flag_definitions.rs` builds the flag
  definitions `evaluate` reads from loaded rows (CQR-229). `payloads.rs` keeps each
  finished SDK payload in memory (CQR-283), and `readers.rs` the SDK connections by their
  client key (CQR-285). `dashboard.rs` reads what the
  dashboard shows, `reader_usage.rs` counts requests per reader and reads them back, and
  `open_streams.rs` records and sums open streams (dashboard cycle).
- `database/migrations/`: forward-only SQL migrations.
- `resources/js/pages/`: Inertia page components.
- `tests/`: feature tests with `#[laravel::test]`. `tests/concurrency.rs` races requests on
  databases of its own, through `concurrent()` in `src/testing.rs`. `tests/load/` puts a
  release build in Podman under load, outside `cargo test` (stress tests cycle).
- `sdk/`: the TypeScript SDK package, `@rs-feature-flags/sdk`. `sdk/src/evaluate.ts`
  ports `src/evaluation.rs` (CQR-231).

## Request flow

1. A route in `src/routes/web.rs` maps to a handler in `src/http/handlers/`.
2. The handler returns `inertia::render("Page", props! { ... })`.
3. `HandleInertiaRequests` adds the shared props: `name`, `status`, `auth.user` and
   `auth.can` (CQR-235).
4. `resources/views/app.html` loads the Vite entry `resources/js/app.tsx` and the page
   component `resources/js/pages/<Page>.tsx`.
5. Later visits go through Inertia's client-side router and return JSON.

API routes live in `src/routes/api.rs` under `/api`, stateless and open to any origin
(`access-control-allow-origin: *`), exposing `etag` since CQR-260. Today there are four: `GET /api/version`,
`GET /api/sdk/{client_key}` for apps since CQR-229, its server-sent events stream
`GET /api/sdk/{client_key}/stream` since CQR-259, and `POST /api/evaluations` for
backends with an API key since CQR-232 (see Evaluation). Routes in the `api` group
always expect JSON, whatever the `Accept` header, so their 401s and 422s are JSON.

## Frontend structure

**Implemented:**

- `resources/js/app.tsx`: `createInertiaApp` with `serverHead`, and a progress bar in
  zinc 500, `#71717a` (CQR-199).
- `resources/js/pages/Error.tsx`, the Inertia error page, the starter's, light only.
- Font: `InterVariable` from `https://rsms.me/inter/inter.css`, loaded in `app.html`, with
  the `cv11` feature set in the `@theme` block of `app.css` (CQR-199).
- The `@/*` import alias points at `resources/js/`.
- `resources/js/components/catalyst/`: the kit's 27 components (CQR-196 and CQR-197),
  formatted to the repo's style, with two type-only lint fixes in `input.tsx` and
  `pagination.tsx`. The sign-in page was the first to import them (CQR-201), and the
  shell is the first to render Catalyst links (CQR-200). The production bundle carries
  no development link warning. `link.tsx` renders Inertia's `Link`, with
  props typed `InertiaLinkProps`, and warns in development about non-app URLs (CQR-198).
- `resources/js/lib/app-href.ts`: `isAppHref`, the pure check behind that warning, with
  its unit test `app-href.test.ts` beside it (CQR-198).
- `resources/views/app.html`: `<html>` carries the kit demo's page colors,
  `text-zinc-950 lg:bg-zinc-100 dark:bg-zinc-900 dark:text-white dark:lg:bg-zinc-950`,
  so Catalyst pages read in both themes at every width (CQR-201).
- `resources/js/layouts/auth-layout.tsx`: the guest layout, around the kit's
  `AuthLayout` (CQR-201).
- `resources/js/pages/Auth/Login.tsx`: the sign-in page, the first page built from the
  kit. It attaches its layout as `Login.layout` (CQR-201).
- `resources/js/types/index.ts`: the `User` type, and the shared props declared on
  `@inertiajs/core`'s `InertiaConfig`, so `usePage().props` is typed everywhere
  (CQR-201).

- `resources/js/layouts/app-layout.tsx`: the shell (CQR-200), attached as
  `Page.layout = AppLayout`, with the shared `name` above the nav. CQR-263 rebuilt it;
  see the end of this section.
- `resources/js/pages/Dashboard.tsx`: the home page, an empty state until the dashboard
  cycle made it board E (CQR-202; see the dashboard cycle below).
- The starter's Welcome page, its WebGPU terrain, `resources/images/`, the `vgpu`
  packages and the WGSL Vite plugin are gone (CQR-202).

Built 2026-12-05 in the cycle
[`cqr-200-build-the-app-shell-layout`](./.cycles/cqr-200-build-the-app-shell-layout/plan.md).

**Implemented (CQR-204),** built 2026-12-05 in the cycle
[`cqr-204-list-flags`](./.cycles/cqr-204-list-flags/plan.md), merged:

- `resources/js/pages/Flags/Index.tsx`: the flags list at `/flags`, a Catalyst table
  with key, type, default value and last updated, 50 per page, and a "Create flag"
  button.
- `resources/js/components/`: `empty-state.tsx`, shared by the dashboard and the flags
  list, `flag-type-badge.tsx`, a colored `Badge` per value type, and `paginator.tsx`,
  which draws a Laravel paginator's `links` with the kit's `Pagination`. Since CQR-265
  each page link is the query of the server's own URL, so it keeps the list's filters.
- `resources/js/types/index.ts` adds `ValueType`, `Flag` and `Paginator<T>`.
- `src/http/handlers/flags.rs`: `index` serves `GET /flags`, behind `Authenticate`,
  newest update first, by `updated_at` then `id` descending, with `paginate(50)`.
- `resources/js/pages/Flags/Show.tsx` and `flags::show` (CQR-205, merged): the flag
  page at `/flags/{key}`, with a back link until CQR-263, the key and type badge, and a description
  list of the description, type, default value (indented JSON for the json type) and
  dates. `Flag` is bound by key through `#[model(route_key = "key")]`, so an unknown
  key or a numeric id is a 404. List rows link to it.
- `resources/js/pages/Flags/Create.tsx`, `flags::create` and `flags::store` (CQR-206,
  merged): the create form at `/flags/create`, posting to `POST /flags`. The `NewFlag`
  fill struct checks the key (required, at most 64 characters, `\A[a-z][a-z0-9_.-]*\z`,
  not `create`, unique) and decodes `value_type` into `ValueType`. The `FitsValueType`
  rule checks the default value against the type during validation, so every error
  shows at once. The handler parses the value, saves the flag and redirects to its
  page. `/flags/create` is registered before `/flags/{flag}` and wins. Since CQR-279,
  when another request saves the same key after the unique rule ran, `handlers::key_taken`
  turns the database's refusal into that rule's error. The `store` of projects,
  environments, saved groups and attributes uses it too.
- `resources/js/components/default-value-input.tsx` draws the default value input for a
  type: a switch with a hidden `true` or `false`, a text input, a number input or a
  monospace textarea. `back-link.tsx` is the chevron link back to the list, on the
  flag page and the form.
- `resources/js/pages/Flags/Edit.tsx`, `flags::edit`, `flags::update` and
  `flags::destroy` (CQR-207, merged): `GET /flags/{flag}/edit`, `PUT /flags/{flag}`
  and `DELETE /flags/{flag}`. The `EditFlag` fill struct has only `description` and the
  default value, so key and type can't change. Its `ValidatesRequest::rules` loads the
  flag with `request.model("flag")` and checks the default value against the stored
  type with `FitsValueType`. CQR-268 took the default value off this form and gave it its
  own route. Delete is permanent and returns to `/flags`. The flag page
  has Edit and Delete buttons, and Delete asks first in a Catalyst `Dialog`.
- `resources/js/lib/default-value.ts`: `defaultValueText`, a flag's value as the text
  its input starts from, the inverse of `ValueType::parse`.
- The `flags` seeder, called by `database`, adds four example flags, one per type.
  `laravel db:seed flags` adds them to an existing database.

**Implemented (CQR-209),** built 2026-12-05 in the cycle
[`cqr-209-list-and-create-environments`](./.cycles/cqr-209-list-and-create-environments/plan.md),
merged as PR #7:

- `src/http/handlers/environments.rs`: `index` serves `GET /environments`, every
  environment by `id` ascending, not paginated. `create` serves
  `GET /environments/create` and `store` takes `POST /environments`, all behind
  `Authenticate`. The `NewEnvironment` fill struct repeats `NewFlag`'s key rules,
  unique on `Environment::key`, plus an optional description of at most 1000
  characters. Saving returns to the list.
- `resources/js/pages/Environments/Index.tsx` and `Create.tsx`: the list, with an
  `EmptyState` when there are none, and the form with key and description.
- `resources/js/types/index.ts` adds `Environment`.
- `resources/js/pages/Environments/Edit.tsx`, `environments::edit`, `update` and
  `destroy` (CQR-210, merged as PR #8): `GET /environments/{environment}/edit`,
  `PUT /environments/{environment}` and `DELETE /environments/{environment}`. The
  `EditEnvironment` fill struct has only `description`, so the key can't change.
  Saving and deleting both return to the list. Delete is permanent, and the form's
  dialog asks first. List rows link to the form.

**Implemented (CQR-211),** built 2026-12-05 in the cycle
[`cqr-211-turn-a-flag-on-or-off-per-environment`](./.cycles/cqr-211-turn-a-flag-on-or-off-per-environment/plan.md),
merged as PR #9:

- `src/http/handlers/flags/environments.rs`: `flags::environments::update` takes
  `PUT /flags/{flag}/environments/{environment}`, behind `Authenticate`. It is the
  app's first nested handler module, declared with `pub mod environments;` in
  `flags.rs`, as `routing.md` nests a sub-resource. The `ToggleEnvironment` input has
  one required `enabled: bool`. The handler upserts the row on the unique pair in one
  statement and returns to the flag page. Both models bind by key, unscoped, since no
  relationship joins them directly.
- `flags::show` loads `flag.flag_environments`, the live revision's rows since CQR-244,
  and passes every environment, oldest first. `Flags/Show.tsx` adds the Environments section, a `SwitchField` each, sending
  `router.put` with `preserveScroll`.
- `resources/js/types/index.ts` adds `FlagEnvironment`, and `Flag` gains an optional
  `flag_environments`, present when loaded.
- `flags::index` (CQR-212, merged as PR #10) loads every listed flag's rows with
  `.with(Flag::flag_environments)`, through `published_revision` since CQR-244, and passes every
  environment, oldest first. `Flags/Index.tsx` adds an Environments column of badges.
- `resources/js/lib/flag-environments.ts` (CQR-212): `enabledEnvironmentIds`, the ids of
  the environments a flag is on in, shared by the list and the flag page, with its unit
  test beside it. CQR-265 replaced it with `activeRules` and dropped the column of badges.

**Implemented (CQR-215),** built 2026-12-05 in the cycle
[`cqr-215-show-each-environments-rules-on-the-flag-page`](./.cycles/cqr-215-show-each-environments-rules-on-the-flag-page/plan.md):

- `flags::show` loads the flag's rows by `id`, each with its `targeting_rules` by
  `position`, then `id`, in one nested, constrained eager load: two queries, whatever
  the number of environments.
- `Flags/Show.tsx`: the Environments section is a list with one block per environment:
  its switch, then its rules as numbered sentences, then "Everyone else gets" the
  default. An off environment shows a line saying apps get no value there, and its
  rules at half opacity. No rules reads "No rules. Everyone gets the default value."
  The page no longer uses `enabledEnvironmentIds`. CQR-267 replaced the list with two
  cards.
- `resources/js/lib/targeting-rules.ts`: `describeCondition` returns sentence parts,
  with the attribute and each value marked as code, and `operatorWords` holds the words
  per operator, such as "is one of" for `in`. Its 9-row test sits beside it.
- `resources/js/types/index.ts` adds `Operator`, `Condition` and `TargetingRule`, and
  `FlagEnvironment` gains an optional `targeting_rules`.
- The `flags` seeder adds one rule to `checkout-redesign` in `development`: `country`
  is one of `BR`, `PT`, serve `true`. Since CQR-222 a second rule there, with no
  conditions, serves `true` to 50% of users by `id`.

**Implemented (CQR-216),** built 2026-12-05 in the cycle
[`cqr-216-add-a-targeting-rule`](./.cycles/cqr-216-add-a-targeting-rule/plan.md):

- `src/http/handlers/flags/environments/rules.rs`, the app's second level of nesting,
  declared with `pub mod rules;` in `flags/environments.rs`. `store` takes
  `POST /flags/{flag}/environments/{environment}/rules`, behind `Authenticate`. `create`
  served the form's page until CQR-269 put the form in a dialog.
- `store` finds the `flag_environments` row with `first_or_create`, creating it off,
  so adding a rule never turns a flag on, and an existing row keeps its state. The new
  rule goes last, at the row's `max(position)` plus 1. It returns to the flag page.
- `NewTargetingRule` is the app's first nested input: an optional `description` of at
  most 255 characters, at most 20 `NewCondition`s and the served `value`. Its `rules`
  hook adds `FitsValueType` for the flag's type to `value`, as `EditDefaultValue` does.
- `NewCondition`: the `attribute` is required, at most 64 characters, a letter or `_`
  then letters, digits, `-` or `_`. The `operator` decodes into `Operator`. The
  `values` need at least one, each at most 255 characters, and `FitsOperator` reads the
  sibling operator: at most 100 for `in` and `not_in`, exactly one for the rest, and a
  number by `evaluation::number` for the numeric four. Labels make the messages read
  "The attribute field is required.", not the list path.
- `attribute` is an `Option<String>` on purpose. The framework skips a `rules` hook when
  any field fails to decode, and a blank attribute arrives as `null`. As an `Option`
  with `required`, it is a rule error, so the served value's error still shows beside
  it. An unknown operator still fails to decode and hides that error, but the form's
  select can't send one.
- `FitsValueType` says "The :attribute must be ...", so it names the field it checks:
  "The default value must be a number." on flags, "The value must be a number." on
  rules.
- `resources/js/components/targeting-rule-form.tsx`, `TargetingRuleForm`, shared with
  the edit form to come. The condition rows live in state, not named inputs, and
  `<Form>`'s `transform` adds them as `conditions`. Each row has an attribute, an
  operator select in `operatorWords`' words, and a value input, or a "one per line"
  textarea for `in` and `not_in`. Errors show under their row. "Add condition" stops at
  20. The serve input is `DefaultValueInput`, which now takes an optional `name`,
  `label` and `when`.
- `resources/js/lib/targeting-rules.ts` adds `takesList`, `valuesText` and
  `valuesFromText`, the text a values input shows and its inverse, with 11 test rows.
  Switching a row's operator converts its text.
- `resources/js/pages/Flags/Rules/Create.tsx`, until CQR-269, and an outline "Add rule"
  button at the end of each environment's block on `Flags/Show`.

**Implemented (CQR-217),** built 2026-12-05 in the cycle
[`cqr-217-edit-and-delete-a-targeting-rule`](./.cycles/cqr-217-edit-and-delete-a-targeting-rule/plan.md):

- `rules::update` takes `PUT .../rules/{targeting_rule}` and `rules::destroy` takes
  `DELETE .../rules/{targeting_rule}`, both under
  `/flags/{flag}/environments/{environment}`. `rules::edit` served the form's page until
  CQR-269. The parameter is `{targeting_rule}`
  because the framework binds a model from the parameter named after its struct.
- A rule binds by id alone, so `ensure_rule_of` checks in each handler that the rule's
  `flag_environments` row is the URL's flag and environment, and 404s otherwise. The
  framework's `scope_bindings` checks only against the parameter just before the
  child, so it can't check both. On `update`, validation runs first, so a foreign rule
  with an invalid body gets validation errors, which only describe that body.
- `update` takes the same `NewTargetingRule` as `store`, so validation is the same by
  construction, and changes `description`, `conditions` and `value`, never
  `position`. `served_value` holds the value parsing both share. `destroy` deletes the
  one rule and leaves a gap in the positions, which ordering doesn't mind.
- `resources/js/pages/Flags/Rules/Edit.tsx`: `TargetingRuleForm` filled from the rule,
  with `method="put"`, and a Delete button whose Catalyst `Dialog` asks first, as
  `DeleteFlag` does. Each rule's line on `Flags/Show` ends with a plain "Edit" link,
  named "Edit rule N" for screen readers. CQR-269 replaced the page with a dialog.

**Implemented (CQR-218),** built 2026-12-05 in the cycle
[`cqr-218-reorder-targeting-rules`](./.cycles/cqr-218-reorder-targeting-rules/plan.md):

- `src/http/handlers/flags/environments/rules/position.rs`, the app's third level of
  nesting and its first sub-resource for a verb outside CRUD: `position::update` takes
  `PUT .../rules/{targeting_rule}/position`. The `MoveRule` input has one required
  `direction`, a `Direction` of `up` or `down`, both declared in that file.
- It calls `rules.rs`'s private `ensure_rule_of`, which a child module may, so a rule
  of another flag or environment is a 404.
- In one `db::transaction`, it reads every rule of the row by `position`, then `id`,
  with `lock_for_update`, so moves on one list wait for each other. It finds the rule's
  neighbor in that list and swaps their positions with `update!`. At either end it
  changes nothing. Reading the list, rather than looking for `position - 1`, steps over
  the gaps a delete leaves.
- `Flags/Show`, until CQR-267 made each rule a card and disabled the two end arrows: each
  rule's line ends with Move up and Move down, arrow icons named
  "Move rule N up" and "Move rule N down", before "Edit". The first rule's Move up and
  the last one's Move down are `invisible`, which hides them from sight, clicks, the
  tab order and screen readers, and keeps the columns lined up. A click sends
  `router.put` with `preserveScroll`.

**Implemented (CQR-219),** built 2026-12-05 in the cycle
[`cqr-219-test-attributes-on-the-flag-page`](./.cycles/cqr-219-test-attributes-on-the-flag-page/plan.md):

- `src/http/handlers/flags/evaluations.rs`: `flags::evaluations::store` takes
  `POST /flags/{flag}/evaluations`, behind `Authenticate`, a sub-resource with `store`
  only. It saves nothing.
- `EvaluateFlag` has one `attributes` text, required, at most 10,000 characters, and a
  JSON object by the `JsonObject` rule: "Enter a JSON object, such as {"country":
  "BR"}." An array or a string is valid JSON but not attributes.
- The handler loads the flag's rows with their rules, as `flags::show` does, and every
  environment by `id`. `definition` builds each environment's `FlagDefinition`, off
  where there is no row, with the flag's key and each rule's rollout since CQR-221, and
  `evaluate` decides. The results go to
  `inertia::flash("evaluations", ...)` as `{ environment_id, value, reason, rule_id? }`
  in environment order, the `Evaluation` shape flattened, and the handler redirects
  to the flag page. It is the app's first use of Inertia flash data.
- Attributes can hold user ids or emails. They travel in the `POST` body, so they stay
  out of the URL, and the framework's request log lines carry only the method and
  route. `src/app.rs` adds `with_errors` with `errors.dont_flash(["attributes"])`, so
  rejected attributes aren't kept in the session as old input either.
- `Flags/Show`, until CQR-266 gave it its own page: a "Test attributes" section after
  Environments, an Inertia `<Form>`
  with `preserveScroll` and `preserveState`, which keeps the uncontrolled textarea's
  text through the redirect. Results show in a Catalyst table: environment, the value
  or "No value", and why. `describeReason` in `lib/targeting-rules.ts` words the
  reason, numbering a rule by its place in the list the page shows.
- `resources/js/types/index.ts` adds `Reason` and `Evaluation`, and types
  `usePage().flash.evaluations` through `InertiaConfig.flashDataType`.

**Implemented (CQR-222),** built 2026-12-06 in the cycle
[`cqr-222-set-a-rollout-in-the-rule-form`](./.cycles/cqr-222-set-a-rollout-in-the-rule-form/plan.md):

- `NewTargetingRule` gains `rollout_percentage` and `hash_attribute`, both
  `Option<String>`. The percentage is text so that `2.5` fails its rule, "Enter a
  whole number from 0 to 100.", rather than decoding: an integer field answers "must be
  an integer" and skips the `rules` hook, which hides the served value's error. A regex
  allows `0` to `100`, with no sign, point or leading zero. A JSON number fails as
  "must be a string"; the form sends text.
- `hash_attribute` is required with a percentage, "Enter the attribute to bucket users
  by.", and otherwise follows a condition's attribute: at most 64 characters, with the
  same pattern and message, repeated because the `validate` attribute takes only
  literals.
- `NewTargetingRule::rollout` returns what `store` and `update` save. With no
  percentage the attribute goes back to `id`, so turning a rollout off leaves nothing
  behind.
- `TargetingRuleForm` gains a fieldset between Conditions and Serve: a "Roll out to a
  percentage of users" switch, on when the rule has a percentage, and, when it's on, a
  Percentage text input with `inputMode="numeric"` and a `%` suffix in an
  `InputGroup`, and a monospace "Bucket users by" starting at `id`. Both are
  `required` named inputs. Off, they aren't rendered, so the form sends neither. There's
  no `min`, `max` or number type, so the server's message shows under the field. The
  percentage's narrow width sits on a wrapper marked `data-slot="control"`, so its
  error isn't squeezed and `Field` still spaces it.
- `Flags/Show`: `ConditionText` became `Parts`, which renders any sentence parts.
  `RuleSentence` reads "50% of users by `id` get `true`" for a rollout with no
  conditions, and otherwise ends "..., serve `true` to 25% of users by `id`".
  `describeRollout` in `lib/targeting-rules.ts` words it, with a 3-row test.
- `TargetingRule` in `types/index.ts` gains `rollout_percentage` and `hash_attribute`.

**Implemented (CQR-223),** built 2026-12-06 in the cycle
[`cqr-223-change-a-rollouts-percentage-from-the-flag-page`](./.cycles/cqr-223-change-a-rollouts-percentage-from-the-flag-page/plan.md):

- `rules::rollout::update` takes `PUT .../rules/{targeting_rule}/rollout`, a
  sub-resource beside `position`, behind `Authenticate`. `NewRollout` has one
  required `rollout_percentage`, text with the rule form's pattern, and every mistake,
  blank included, reads "Enter a whole number from 0 to 100."
- After validation, `ensure_rule_of` 404s a rule of another flag or environment, and
  a rule without a percentage 404s too: turning a rollout on or off stays in the rule
  form. `update!` changes only `rollout_percentage`; the parse after the pattern is
  guarded with `invalid!` rather than saving `None`.
- `Flags/Show`, until CQR-267's `RolloutForm`: `RolloutControl` under each rollout rule's
  sentence and description,
  an Inertia `<Form>` with `preserveScroll` and `preserveState`: a narrow numeric
  text input with a `%` suffix and an outline Save, both labeled for the rule's
  number. Each `<Form>` keeps its own errors, so an error shows under the rule that was
  saved only, and the typed text stays.

**Implemented (CQR-225),** built 2026-12-06 in the cycle
[`cqr-225-list-and-create-sdk-connections`](./.cycles/cqr-225-list-and-create-sdk-connections/plan.md):

- `src/http/handlers/sdk_connections.rs`: `index` serves `GET /sdk-connections`,
  every connection with its environment, by `id` ascending, not paginated. `create`
  serves `GET /sdk-connections/create` with every environment, and `store` takes
  `POST /sdk-connections`, all behind `Authenticate`. The `NewSdkConnection` fill
  struct has a required `name` of at most 64 characters and a required
  `environment_id` that must exist, labeled "environment" in messages. It has no
  `client_key`, so a key sent with the form is dropped and the model's hook generates
  one. Saving returns to the list.
- `resources/js/pages/SdkConnections/Index.tsx` and `Create.tsx`: the list, with an
  `EmptyState` when there are none, and the form with a name and an environment
  `Select` that starts on a disabled "Choose an environment".
- `resources/js/components/copy-button.tsx`: `CopyButton`, a plain button that writes
  its `text` with `navigator.clipboard.writeText` and reads "Copied" or "Couldn't
  copy" for two seconds.
- `resources/js/types/index.ts` adds `SdkConnection`, with an optional `environment`.
- The `sdk_connections` seeder, called by `database` after `flags`, adds "Example web
  app" on `development` when that environment exists, so `laravel db:seed
  sdk_connections` alone adds nothing.
- `show`, `edit`, `update` and `destroy` (CQR-226): `GET /sdk-connections/{sdk_connection}`,
  `GET .../edit`, `PUT` and `DELETE`, bound by `id`, so any other id is a 404. `show`
  and `edit` load the environment. The `EditSdkConnection` fill struct has only
  `name`, so the environment and the key can't change. `store` and `update` land on
  the connection's page, `destroy` on the list. Delete is permanent, and the edit
  form's dialog asks first.
- `SdkConnections/Show.tsx`: a description list with the name, the environment, the
  key with `CopyButton` and the public-key note, and the created time. Since CQR-229
  an Endpoint row after the key shows the `endpoint` prop, the absolute
  `GET /api/sdk/{client_key}` URL that `route!` builds from the request's host, with
  `CopyButton`. Since CQR-259 that row is "Payload URL", and a "Stream URL" row follows
  with the `stream_endpoint` prop, `CopyButton` and a line on what the stream sends.
  `SdkConnections/Edit.tsx`: the name, the environment and the key as disabled
  fields, and the delete dialog. List rows link to the page, and their `CopyButton`
  is `relative`, so it sits above the row's link.

**Implemented (CQR-228),** built 2026-12-06 in the cycle
[`cqr-228-list-create-and-delete-api-keys`](./.cycles/cqr-228-list-create-and-delete-api-keys/plan.md):

- `src/http/handlers/api_keys.rs`: `index` serves `GET /api-keys`, every key with its
  environment, by `id` descending, not paginated. `create` serves
  `GET /api-keys/create` with every environment, `store` takes `POST /api-keys`, and
  `destroy` takes `DELETE /api-keys/{api_key}`, bound by `id`, all behind
  `Authenticate`. The `NewApiKey` input, with no `fills`, has a required `name` of at
  most 100 characters and a required `environment_id` that must exist, labeled
  "environment". `store` calls `ApiKey::issue` and flashes `issued_key`, the name and
  the secret, with `inertia::flash`, then returns to the list. No edit page and no
  show page.
- `resources/js/pages/ApiKeys/Index.tsx`: the list, with an `EmptyState` when there
  are none. When the page's flash has `issued_key`, a green callout above the table
  holds the name, "Copy this key now. You won't see it again." and the secret with
  `CopyButton`. Rows aren't links. Each ends with Delete and its own confirmation
  `Dialog`, which names the key and its environment and sends `router.delete`.
  `ApiKeys/Create.tsx`: the name and an environment `Select` that starts on "Choose an
  environment".
- `resources/js/types/index.ts` adds `ApiKey`, with `prefix` and an optional
  `environment`, and `IssuedKey`, typed as `issued_key` in Inertia's flash data.
- Since CQR-232, `index` also passes `app_url`, and the callout adds "Try it:" with its
  own `CopyButton` above a `curl` call to `POST /api/evaluations` with the new secret,
  in a `pre` that scrolls sideways. `resources/js/lib/evaluation-curl.ts` builds it.

**Implemented (CQR-263),** built 2026-12-16 in the cycle
[`cqr-263-group-the-sidebar-and-add-a-top-bar`](./.cycles/cqr-263-group-the-sidebar-and-add-a-top-bar/plan.md):

- `lib/navigation.ts` holds the sidebar's groups as data: each item's href, icon, the
  ability that shows it (`can`) and another path it covers (`also`, `/invitations` for
  Users). `visibleGroups(can)` and `currentItem(url)` read it, with 8 Vitest tests.
- `layouts/app-frame.tsx` is the frame: a fixed sidebar from `lg` up, the same sidebar in
  a drawer below it, a top bar, and the page at `max-w-6xl`. It replaces the kit's
  `SidebarLayout`, which has no slot for a top bar and stays as shipped, unused.
- The top bar has `components/breadcrumbs.tsx` on the left and the account menu, with the
  name, email and Sign out, on the right. Below `sm` the trail is the page and its parent.
- The first crumb is the current sidebar item. A page names the rest with a layout
  function, which Inertia calls with the page's props on the server and the client:
  `Edit.layout = ({ flag }) => [AppLayout, crumbs(flagCrumb(flag), { name: 'Edit' })]`,
  from `lib/crumbs.ts`. It has to be an arrow function, since that's how Inertia tells it
  from a component. `BackLink` is gone.

**Implemented (CQR-264),** built 2026-12-16 in the cycle
[`cqr-264-put-every-list-in-a-card`](./.cycles/cqr-264-put-every-list-in-a-card/plan.md):

- `components/card.tsx` has `Card`, the app's one card, which sets the kit's `--gutter`,
  and `TableCard`, a card around the kit's `Table` with `bleed`, so the table runs to the
  card's edges and scrolls sideways inside it. `TableCard` is `relative`, which keeps an
  `sr-only` column header from widening the page.
- `components/page-header.tsx` is a list page's title, its one line and its action. The
  nine lists apart from Flags use both; the audit log, a list, sits in a plain `Card`.

**Implemented (CQR-265),** built 2026-12-16 in the cycle
[`cqr-265-search-flags-and-list-drafts`](./.cycles/cqr-265-search-flags-and-list-drafts/plan.md):

- `FlagFilter` adds `search`, at most 64 characters, and `status`, where `draft` is the
  only value. A bad value is dropped, as for every `#[laravel::query]` field.
  `FlagFilter::matching` is the query under the search and the project, and
  `FlagFilter::drafts` narrows it with `has_where` on an open draft. The list and
  `FlagCounts { all, drafts }`, the two tabs' counts, share them.
- The search is `Flag::key.contains`, in any case, with `%` and `_` taken literally.
- The live rows load `with_count(FlagEnvironment::targeting_rules)`, sent as
  `targeting_rules_count`. `activeRules` in `lib/flag-environments.ts` adds up the rows
  that are on. The page no longer gets `environments`.
- `lib/flag-filter.ts` has the page's `FlagFilter` type and `flagsHref`, the list's URL
  under a filter. `lib/paginator.ts` has `pageHref`.
- `components/link-tabs.tsx`: tabs that are links, in a `nav`, each with an optional
  count.
- The search field visits 300 ms after the last key, with `replace` and
  `preserveState`, so it keeps its focus and adds no history entry.

**Implemented (CQR-266),** built 2026-12-16 in the cycle
[`cqr-266-give-the-flag-page-four-tabs`](./.cycles/cqr-266-give-the-flag-page-four-tabs/plan.md):

- A flag's page is four URLs: `flags::show` at `/flags/{flag}`, `flags::draft::show` at
  `/flags/{flag}/draft`, `flags::evaluations::create` at `/flags/{flag}/evaluations/create`
  and `flags::revisions::index` at `/flags/{flag}/revisions`.
- `actions::revisions::heads(&flag)` loads `Heads { live, draft }` with their rows.
  `flags::header(&flag, &heads)` makes each page's `header`: the project, the live
  revision's number, the draft's number and change count, and `viewing_live`, which
  `Header::viewing` sets from `?view=live` while a draft is open.
- `flags::draft::show` passes `review`: the draft with its creator, its changes and
  `blocked_by`, or null when no draft is open. `flags::revisions::show` redirects a draft
  there, and so does a restore.
- `flags::evaluations::create` passes the shown `revision`. `store` redirects to it, with
  `?view=live` when it evaluated the live revision while a draft is open.
- `layouts/flag-layout.tsx` is a second layout inside `AppLayout`, given
  `{ flag, header, tab }` by each page: the key, type, description, project and dates, the
  revision picker, the actions menu with Delete's dialog, the tabs and the draft bar. The
  picker keeps the page's state, so attributes typed on Test stay when the revision
  changes.
- `lib/flag-tabs.ts` has `flagTabs` and `revisionPage`, where the picker leads from a tab.
  `components/revision-changes.tsx` lists the changes for `Flags/Draft` and
  `Flags/Revisions/Show`.
- In TypeScript, `FlagHeader` and `OpenDraft` are new, and `Flag` loses `project`.

**Implemented (CQR-267),** built 2026-12-16 in the cycle
[`cqr-267-show-environments-and-rules-as-cards`](./.cycles/cqr-267-show-environments-and-rules-as-cards/plan.md):

- `Flags/Show` is the published notice and two cards. It maps the shown revision's rows by
  environment id for both, and the live one's for the marks when it shows a draft.
- `components/environments-card.tsx`: a tile per environment with its switch, or its On or
  Off badge for those who can't change it, and the line linking to `/environments` when
  there are none.
- `components/rules-card.tsx`: a tab per environment with its rule count, starting on the
  first protected environment, else the first. The open tab is component state, which
  Inertia keeps through a PUT, a POST or a DELETE. The last row is the default value.
- `components/rule-card.tsx`: the number, title and mark, the If, And, Serve and To lines as
  a `dl`, the schema warning, and Move up, Move down and Edit. Cards are keyed by
  `origin_id`, since the first change opens a draft whose rules have new ids.
- `RolloutForm`, in the same file, holds a typed percentage only while it differs from the
  saved one. The bar follows it through `percentageOf`, Save to draft shows beside it, and
  Enter in an unchanged field sends nothing.
- `lib/rule-marks.ts`: `ruleMark(rule, liveRules)` is New, Edited or null. It compares what
  `actions::revisions::diff` compares: description, conditions, value and rollout.
- `lib/targeting-rules.ts`: `describeCondition` takes a limit, after which it ends with "and
  N more". The card passes 4 and the review none. `ruleTitle` and `percentageOf` are new.
- `components/flag-value.tsx` draws a value by the flag's type: a dot and the word for a
  boolean, `Code` for a string or number, a block for JSON.
- `components/tabs.tsx`: `Tabs` wraps Headless UI's `TabGroup`, for the environments and for
  Fields and Edit as JSON on Test. It shares `tabClass` and `useTabInView` with `LinkTabs`.
  The hook scrolls a row to its current tab, which a phone may cut off.

**Implemented (CQR-268),** built 2026-12-16 in the cycle
[`cqr-268-change-the-default-value-from-the-flag-page`](./.cycles/cqr-268-change-the-default-value-from-the-flag-page/plan.md):

- `flags::default_value::update` takes `PUT /flags/{flag}/default-value`. `EditDefaultValue`
  needs `FlagPolicy::update` and checks the value against the flag's stored type with
  `FitsValueType`. A value that differs from the current revision's goes to the draft, and an
  unchanged one opens nothing.
- `EditFlag` has the description and the project, so `flags::update` never opens a draft and
  `flags::edit` passes no default value. A default value sent there is ignored.
- `components/default-value-control.tsx`, in the last row of the Rules card for those who
  change flags: a `Select` that saves on change for a boolean, else the value with an Edit
  button and a dialog around `DefaultValueInput`. The dialog closes when the save succeeds.

**Implemented (CQR-269),** built 2026-12-16 in the cycle
[`cqr-269-add-and-edit-rules-in-a-dialog`](./.cycles/cqr-269-add-and-edit-rules-in-a-dialog/plan.md):

- `components/rule-dialog.tsx`, `RuleDialog`: a 3xl Catalyst `Dialog` for a new rule, or for
  the rule in `editing`. The Rules card opens one for the open tab's environment, and each
  rule card has its own. Headless UI unmounts a closed dialog, so it always starts from the
  saved rule.
- `TargetingRuleForm` is the dialog's body and footer: Description, Conditions, Serve,
  Rollout, then Delete rule, Cancel and "Save to draft". `onSuccess` closes it. `onError`
  focuses the first invalid field, since the button is below them all. Delete rule asks
  nothing, as it only changes the draft.
- `components/percentage-input.tsx`: `PercentageInput`, the number with its % sign, which the
  rule card's rollout uses too, and `PercentageField`, with a native range slider beside it.
  Text that isn't a percentage leaves the slider where it was.
- `pages/Flags/Rules/`, `rules::create`, `rules::edit`, their routes and
  `GroupSummary::named_in` are gone. The old edit link is a 404. The old add link is a 405,
  because `/rules/{targeting_rule}` still takes PUT and DELETE.

**Implemented (CQR-270),** built 2026-12-16 in the cycle
[`cqr-270-review-a-draft-in-two-columns`](./.cycles/cqr-270-review-a-draft-in-two-columns/plan.md):

- `lib/revision-changes.ts`: `describeRule(rule, groups, { against, limit })` is a rule's
  sentence as parts. With `against`, the rule's other version, it marks the parts that version
  doesn't have as `changed`. `pairUp` matches conditions by being equal, then by attribute and
  operator, then by attribute. Changed values of a list come first and all show; unchanged
  ones are cut to four. `rolloutNote`, `keyList`, `reachText` and `changeCount` are the rest of
  the review's wording.
- `components/rule-sentence.tsx` has `ServedValue`, `Parts`, `Before` (`<del>`, red) and
  `After` (`<ins>`, green and bold). `Parts` takes one of the two for its changed parts.
  `RuleSentence` is gone.
- `components/revision-changes.tsx` is one card for `Flags/Draft` and `Flags/Revisions/Show`:
  the change count, "Every environment" for the default value, a group per environment that
  changes, and one line for the rest. Both handlers pass `saved_groups`, and
  `Change::Rollout` carries its `rule`, so its title can name it. `webhooks::change_body`
  leaves that rule out, so a `flags.published` body is as CQR-262 documented it.
- `flags::draft::show`'s review adds `reaches`, the keys of `Review::reaching` in environment
  order, and `live`, the base's `publisher` name and `published_at`.
- `Flags/Draft` is a grid of two columns from `xl` for those who change flags. The Publish
  panel is second in the document and sticky on the right, so a phone shows it between the
  changes and the activity. Viewers get one column and no panel.

**Implemented (CQR-271),** built 2026-12-17 in the cycle
[`cqr-271-lay-out-test-and-history`](./.cycles/cqr-271-lay-out-test-and-history/plan.md):

- `Flags/Evaluations/Create` is two cards, side by side from `xl`: Test attributes, and "What
  this user gets", which names the revision it ran on and lists each environment's value and
  reason, with the rule's description when it has one. The list is an `aria-live` region.
  `TestAttributesInput`'s fields are one column from `xl` and two from `2xl`.
- `Flags/Revisions/Index` is a card with an `<ol>` of revisions in place of the table, and
  Recent changes as a second card, beside it from `xl`. Each item links its number, then has
  the badge, the comment, the summary, the people and the date. The draft has Review for every
  role. Past published revisions have Restore for those who change flags, disabled while a
  draft is open, and described by the note under the list.
- `components/restore-button.tsx`, `RestoreButton`, posts the restoration. The list and
  `Flags/Revisions/Show` both use it.

## Auth

**Implemented:** `src/app.rs` configures a session guard for the `User` model.

**Implemented (CQR-201),** built 2026-12-04 in the cycle
[`cqr-201-add-sign-in-and-sign-out`](./.cycles/cqr-201-add-sign-in-and-sign-out/plan.md):

- `src/http/handlers/session.rs`: `create` renders `Auth/Login` and is marked
  `#[laravel::auth::page(login)]`, `store` signs in with `Auth<User>::attempt`, and
  `destroy` signs out.
- Routes: `GET /login` and `POST /login` behind `RedirectIfAuthenticated`, and
  `POST /logout` behind `Authenticate`.
- Emails are lowercased before the attempt, since PostgreSQL compares text
  case-sensitively.
- "Remember me" sets the framework's 400-day cookie. Signing out invalidates it on every
  device.
- A throttle allows 5 failed attempts per minute per email and IP, on the default cache
  store. It is a rate: once the 5 are used, one more frees up about every 12 seconds. A
  lockout is a validation error on `email` with the seconds to wait, not a `429`. A
  successful sign-in resets the count. Since CQR-275 it is the framework's
  `.throttle(Limit::per_minute(5))` on the attempt, which counts before it checks the
  password, so guesses sent together share the 5. An IPv6 client counts by its `/64`
  block.
- `HandleInertiaRequests` shares `auth.user`: `id`, `name` and `email`, or `null`.
- After signing in, `Redirect::intended` falls back to the dashboard (CQR-202). After
  signing out, the user lands on `/login`.
- Users come from the `database` seeder only: `test@example.com`, password `password`,
  for local development. There is no public sign-up and no way to create a user in
  production yet.
- Backends authenticate with an API key instead, on `POST /api/evaluations` only
  (CQR-232, see Evaluation).

**Implemented (CQR-234),** built 2026-12-07 in the cycle
[`cqr-234-add-a-role-to-every-user`](./.cycles/cqr-234-add-a-role-to-every-user/plan.md):

- A forward migration, `add_role_to_users_table`, adds `users.role`, a string of at
  most 16 characters defaulting to `viewer`, then sets every existing row to `admin`, in
  the same transaction. Users from v1 keep changing everything; a user inserted later
  without a role can change nothing.
- `src/models/user.rs`: `Role`, an enum column stored snake_case (`viewer`, `editor`,
  `admin`) that derives `Enum`, and `#[default] role: Role` on `User`. A row with any
  other role fails to load. `User::can_edit()` is true for editors and admins,
  `User::is_admin()` for admins.
- `UserFactory` makes admins, with `editor()` and `viewer()` states, so tests that sign
  in and change things need no role.
- `HandleInertiaRequests` adds `role` to `auth.user`. The `User` type gains it.
- The `database` seeder adds `editor@example.com` (Ana Souza) and `viewer@example.com`
  (Bruno Lima) beside `test@example.com`, all with password `password`.
- Nothing checks the role yet. CQR-235 adds the policies.

**Implemented (CQR-235),** built 2026-12-07 in the cycle
[`cqr-235-make-viewers-read-only`](./.cycles/cqr-235-make-viewers-read-only/plan.md):

- One `#[policy]` per resource, beside its model: `FlagPolicy` and
  `SdkConnectionPolicy` let editors and admins `create`, `update` and `delete`, and
  `EnvironmentPolicy` lets admins only. `ApiKeyPolicy` has `create` and `delete`, admins
  only, and no `update`, since nothing edits a key.
- Every write checks its policy before it validates or saves: the input structs with
  `#[validate(authorize(Policy::ability, route("param")))]`, or a hand-written
  `authorize` where the input loads the flag itself, and handlers without an input with
  `user.authorize(...)`. The rule, move, rollout and switch writes all check
  `FlagPolicy::update` on their flag. A refused write is a 403 and changes nothing.
- The create and edit form pages check the same ability as the form they render, so a
  viewer gets a 403 on `/flags/create` too.
- Reading stays open to every role, and so does "Test attributes", which writes
  nothing.
- `HandleInertiaRequests` shares `auth.can`: `manage_flags`, `manage_environments`,
  `manage_sdk_connections` and `manage_api_keys`, each the `create` ability of its
  policy, all `false` for a guest. `manage_users` (CQR-237), `manage_projects`
  (CQR-241), `manage_saved_groups` (CQR-251), `manage_attributes` (CQR-256) and
  `manage_webhooks` (CQR-261) came later. Pages hide the buttons a role can't use: a viewer's
  flag page shows an On or Off badge in place of each switch, with no rule controls.

**Implemented (CQR-236),** built 2026-12-07 in the cycle
[`cqr-236-protect-production-from-editors`](./.cycles/cqr-236-protect-production-from-editors/plan.md):

- `FlagPolicy::update_environment(user, flag, environment)` passed admins, and editors
  where the environment isn't `protected` (see Data), until CQR-245 sent every change
  to a draft and dropped it. The switch, the rule create, edit,
  update and delete, the move and the rollout check it in place of
  `FlagPolicy::update`: the three inputs through
  `#[validate(authorize(FlagPolicy::update_environment, route("flag"), route("environment")))]`,
  `NewTargetingRule` in its own `authorize`, and the rule handlers through
  `user.authorize(.., (&flag, &environment))`.
- `flags::show` adds `changeable_environments`, the keys of the environments where the
  user passes that ability, so the page asks the policy rather than the role. A
  protected environment shows an editor its On or Off badge and "Only admins can change
  {environment}." with a lock, in place of its controls. A viewer gets the badge alone.
- Flag create, edit and delete keep `FlagPolicy::create`, `update` and `delete`, so an
  editor still changes a flag's default value or deletes it (see Known technical gaps).

**Implemented (CQR-237),** built 2026-12-07 in the cycle
[`cqr-237-manage-users`](./.cycles/cqr-237-manage-users/plan.md):

- `UserPolicy` in `src/models/user.rs`: `view_any`, `update` and `delete`, admins only.
  `auth.can.manage_users` comes from `view_any`, and the sidebar shows Users only then.
- `src/http/handlers/users.rs`: `index` on `GET /users`, users by name; `update` on
  `PUT /users/{user}` with `ChangeRole { role }`; `destroy` on `DELETE /users/{user}`.
  Both writes redirect to `/users`.
- Changing your own role is a `role` error and removing yourself a `user` error. The
  self and last-admin rules are errors on the page, not 403s, so they sit in the
  handler, not the policy.
- `User::is_last_admin` reads the admins' ids with `lock_for_update`, and both writes
  call it inside `db::transaction` before demoting or deleting: "Keep at least one
  admin." In one request the last admin can only be the one acting, whom the self rule
  already stops; the lock is for two admins demoting or removing each other at once.
- Removing deletes the row. The session guard finds no user behind the session or the
  remember cookie on the next request, so the user lands on `/login`.

**Implemented (CQR-238),** built 2026-12-07 in the cycle
[`cqr-238-invite-a-user`](./.cycles/cqr-238-invite-a-user/plan.md):

- `InvitationPolicy` in `src/models/invitation.rs`: `create` and `delete`, admins only.
  The Users page is admin-only already, so no new `auth.can` key.
- `src/http/handlers/invitations.rs`, behind `Authenticate`: `create` on
  `GET /invitations/create` renders `Invitations/Create`; `store` on `POST /invitations`
  takes `NewInvitation { email, role }` with `authorize(InvitationPolicy::create)`;
  `destroy` on `DELETE /invitations/{invitation}`. Both writes redirect to `/users`.
- `store` lowercases the email first, as sign-in does (CQR-201). A user's email is an
  `email` error, "Someone already uses this email.", and a pending invitation's is
  "There's already a pending invitation for this email." An expired or accepted one
  doesn't block a new invitation. Since CQR-278 both checks run in the insert's
  transaction, which starts with `pg_advisory_xact_lock(hashtext(email))`, so two admins
  inviting one email at once leave one invitation.
- `store` flashes `issued_invitation`, the email, the link and the expiry, once, as
  API keys flash their secret (CQR-228). The link is `{APP_URL}/invitations/{token}`,
  since the admin pastes it elsewhere. CQR-239 serves that path.
- `users::index` adds `invitations`: the pending ones with their `inviter`, soonest
  expiry first.

**Implemented (CQR-239),** built 2026-12-07 in the cycle
[`cqr-239-accept-an-invitation`](./.cycles/cqr-239-accept-an-invitation/plan.md):

- `src/http/handlers/invitation_acceptances.rs`, a sub-resource of invitations, in the
  `RedirectIfAuthenticated` group beside `/login`: `create` on
  `GET /invitations/{invitation}` renders `Invitations/Accept` with the invitation's
  `email` and `role`; `store` on `POST /invitations/{invitation}` takes
  `NewAccount { name, password }`. A signed-in user goes to the dashboard.
- The parameter is `{invitation}` but holds the link's token, read as
  `Params<String>`: the router allows one parameter name per position, and
  `DELETE /invitations/{invitation}` takes the id. `/invitations/create` is a fixed
  segment, so it still wins.
- `NewAccount`: `name` required, at most 255 characters; `password` with
  `password(min = 12)`, "Use at least 12 characters.", and `confirmed`, "The passwords
  don't match."
- `store` runs `db::transaction`: `find_pending` again, `create!(User)` with the
  invitation's email and role, then `accepted_at`. `auth.login` comes after the commit,
  so a rolled-back accept leaves no session. `email_verified_at` stays empty: the
  admin sent the link, not the app.
- `find_pending` takes `lock_for_update`, so a second submit of one link waits for the
  first and then finds it accepted.
- A missing invitation is `NoLongerValid`, which derives `Status` with
  `#[status(404)]` and the message "This invitation link is no longer valid. Ask an
  admin for a new one." HTML error pages show only the reason phrase for a 404, so
  `src/app.rs` registers a renderer that puts the message on the `Error` page; JSON
  requests keep the default, which already carries it.

**Implemented (CQR-200 and CQR-202),** built 2026-12-05 in the cycle
[`cqr-200-build-the-app-shell-layout`](./.cycles/cqr-200-build-the-app-shell-layout/plan.md):

- `src/http/handlers/dashboard.rs`: `show` renders `Dashboard` and is marked
  `#[laravel::auth::page(home)]`.
- `GET /` redirects to `/dashboard`, and `GET /dashboard` renders it, both behind
  `Authenticate`. Guests go to `/login`, and signed-in visits to `/login` go to the
  dashboard.
- `HandleInertiaRequests::configure` encrypts every page's history, and signing out
  calls `inertia::clear_history()`. After signing out, Back can't show admin pages. It
  needs Web Crypto, so HTTPS or `localhost`.

**Implemented (dashboard cycle),** built 2026-12-17 in the cycle
[`dashboard`](./.cycles/dashboard/plan.md) on `feat/dashboard`, with no ticket yet:

- `dashboard::show` reads `?environment`, `?differs` and `?page`. A missing or unknown key
  opens the first protected environment, else the first. It sends `environments`, each
  card's `flags_on`, `partial`, `requests_24h` and `health`, then `environment`,
  `total_flags`, `tiles` (`drafts` and `streams_open`), `hourly`, `readers`, `flags` (50 a
  page) and `filter`. Admins also get `webhooks`; for anyone else the key is missing.
- `src/actions/dashboard.rs`: `FlagStates` loads every flag's live state in every
  environment in five queries, for the cards and the table's State and Elsewhere.
  `EnvironmentDetails` loads the open drafts that reach the environment, through
  `revisions::review`'s `reaching`, its open streams and its readers. `WebhookRow` takes a
  webhook's status from its latest delivery and counts its last 24 hours' events. `Health`
  is Failing (from the webhooks the user can see), No readers, Quiet or Healthy, the first
  that holds.
- `src/actions/reader_usage.rs`: `Traffic` reads the last 24 hours of `reader_usage` once per
  page, for the environment's 24 points, each environment's total and each reader's.
- `resources/js/pages/Dashboard.tsx`, with `environment-cards.tsx`, `dashboard-tiles.tsx`,
  `hourly-chart.tsx`, `readers-card.tsx` and `webhooks-card.tsx` in `components/`.
  `lib/dashboard.ts` writes the texts, and `lib/hourly-chart.ts` the chart's labels, scale
  and path. The chart is plain SVG, with a crosshair and tooltip for a pointer, a tap or the
  arrow keys, a hidden summary and table, and hours in the browser's time zone, read through
  `useSyncExternalStore` so a server render and hydration agree on UTC first.

## Data

**Implemented:** migrations for `users`, `cache` and `jobs`. One model, `User`. Since
CQR-283 a migration drops `cache` and `cache_locks`.

**Implemented (CQR-203),** built 2026-12-05 in the cycle
[`cqr-203-add-the-flags-table-and-flag-model`](./.cycles/cqr-203-add-the-flags-table-and-flag-model/plan.md),
merged:

- The `flags` table: `id`, `key` (unique, at most 64 characters), `value_type`,
  `description` (nullable text), `default_value` (`jsonb`) and timestamps.
- `src/models/flag.rs`: the `Flag` model, the `ValueType` enum column (`boolean`,
  `string`, `number`, `json`) and `FlagFactory`, a boolean flag with `string()`,
  `number()` and `json()` states.
- `ValueType::parse` turns the text a form submits into a value of the type, or
  rejects it. Booleans take only `true` and `false`, numbers go through
  `serde_json::Number`, so `3` stays an integer, and json takes any valid JSON.

**Implemented (CQR-208),** built 2026-12-05 in the cycle
[`cqr-208-add-the-environments-table-and-environment-model`](./.cycles/cqr-208-add-the-environments-table-and-environment-model/plan.md),
merged as PR #6:

- The `environments` table: `id`, `key` (unique, at most 64 characters), `description`
  (nullable text) and timestamps. The migration leaves it empty.
- `src/models/environment.rs`: the `Environment` model, bound by key through
  `#[model(route_key = "key")]`, and `EnvironmentFactory`, a unique slug key with a
  sentence for a description.
- The `environments` seeder adds `development`, `staging` and `production`, one insert
  each, so their ids follow that order, which is the order the admin lists them in.
  `database` calls it before `flags`. `laravel db:seed environments` adds them to an
  existing database, once: the unique key rejects a second run.
- Since CQR-236, `environments.protected`, a boolean defaulting to false, added by the
  forward migration `add_protected_to_environments_table`, which protects nothing: it
  can't know which environment is production. `#[default] protected: bool` on
  `Environment`, a `protected()` factory state, and a "Protected" switch on both
  environment forms. The inputs take it as `#[serde(default)] bool`, since a browser
  leaves an unticked switch out. The seeder protects `production` only.

**Implemented (CQR-211),** built 2026-12-05 in the cycle
[`cqr-211-turn-a-flag-on-or-off-per-environment`](./.cycles/cqr-211-turn-a-flag-on-or-off-per-environment/plan.md),
merged as PR #9:

- The `flag_environments` table: `id`, `flag_id` and `environment_id`, each a foreign
  key with `cascade_on_delete`, `enabled` (boolean, default false), timestamps, and a
  unique index on the pair, on `(flag_revision_id, environment_id)` since CQR-244. A
  missing row means off. Deleting a flag or an environment
  deletes its rows.
- `src/models/flag_environment.rs`: `FlagEnvironment`, the app's first relationships,
  `#[belongs_to]` flag and environment, and `FlagEnvironmentFactory`, an on row with a
  new flag and environment. `Flag` had `#[has_many] flag_environments` until CQR-244
  moved rows under revisions. Unloaded, a relationship stays out of the JSON.
- The `flags` seeder turns `checkout-redesign` on in `development` when that
  environment exists, so `laravel db:seed flags` alone still works.

**Implemented (CQR-213),** built 2026-12-05 in the cycle
[`cqr-213-add-the-targeting-rules-table-and-targeting-rule-model`](./.cycles/cqr-213-add-the-targeting-rules-table-and-targeting-rule-model/plan.md):

- The `targeting_rules` table: `id`, `flag_environment_id` (foreign key with
  `cascade_on_delete`), `position` (integer), `description` (nullable text),
  `conditions` (`jsonb`), `value` (`jsonb`) and timestamps, with a plain index on
  `(flag_environment_id, position)`. The index is not unique, so swapping two rules'
  positions needs no temporary value. Deleting a flag, an environment or a
  `flag_environments` row deletes its rules.
- `src/models/targeting_rule.rs`: `TargetingRule`, `#[belongs_to] flag_environment`.
  `conditions` is `Json<Vec<Condition>>` and serializes as a plain list. A `Condition`
  has an `attribute`, an `Operator` and `values`, a list of strings: `in` and `not_in`
  take several, the other operators one. `Operator` stores snake_case: `equals`,
  `not_equals`, `in`, `not_in`, `contains`, `greater_than`, `greater_than_or_equal`,
  `less_than`, `less_than_or_equal`. `Condition::new` builds one from string slices.
  `Operator` also derives `Enum` (CQR-216), so an input field accepts only those
  names, and `takes_a_list` and `is_numeric` group them.
  `TargetingRuleFactory` makes a rule at position 1 matching `country equals BR` and
  serving `true`.
- `FlagEnvironment` has `#[has_many] targeting_rules`. Callers order by `position`, then
  `id`.

**Implemented (CQR-220),** built 2026-12-06 in the cycle
[`cqr-220-add-rollout-columns-to-targeting-rules`](./.cycles/cqr-220-add-rollout-columns-to-targeting-rules/plan.md):

- A forward migration, `add_rollout_to_targeting_rules_table`, adds two columns to
  `targeting_rules`: `rollout_percentage`, a nullable integer, and `hash_attribute`, a
  string defaulting to `id`. Existing rules get no percentage and `id`, so they serve
  every matching user as before. The schema doesn't check 0 to 100; the rule form will
  (CQR-222).
- `TargetingRule` reads them as `rollout_percentage: Option<i32>` and
  `#[default] hash_attribute: String`, so `create!` may leave both out. `None` serves
  every matching user, `Some(0)` pauses the rule, and the attribute is only read when
  there's a percentage. Both serialize with the rule, `rollout_percentage` as `null`
  when unset.
- `TargetingRuleFactory::rollout(percentage)` sets a percentage. The default factory
  rule has none.
- Evaluation reads them since CQR-221: `definition` turns a percentage and its
  attribute into a `Rollout` on the rule's definition. The rule form sets them since
  CQR-222.

**Implemented (CQR-224),** built 2026-12-06 in the cycle
[`cqr-224-add-the-sdk-connections-table-and-sdk-connection-model`](./.cycles/cqr-224-add-the-sdk-connections-table-and-sdk-connection-model/plan.md):

- The `sdk_connections` table: `id`, `name` (at most 64 characters, not unique),
  `environment_id` (foreign key with `cascade_on_delete`), `client_key` (unique) and
  timestamps. Deleting an environment deletes its connections.
- `src/models/sdk_connection.rs`: `SdkConnection`, `#[belongs_to] environment`, the
  app's first model hook. `#[model(hooks)]` and a `creating` hook set `client_key` to
  `sdk-` and `str::random(16)` on every insert, replacing any key a caller passes, so
  `create!` leaves it out. Nothing updates the key or the environment.
  `SdkConnectionFactory` makes a `fake.company()` name in a new environment.
- `Environment` has `#[has_many] sdk_connections`. Unloaded, it stays out of the JSON.

**Implemented (CQR-227),** built 2026-12-06 in the cycle
[`cqr-227-add-the-api-keys-table-and-api-key-model`](./.cycles/cqr-227-add-the-api-keys-table-and-api-key-model/plan.md):

- The `api_keys` table: `id`, `environment_id` (foreign key with `cascade_on_delete`),
  `name` (at most 100 characters, not unique), `prefix` (8 characters, not unique),
  `secret_hash` (64 characters, unique) and timestamps. Deleting an environment deletes
  its keys, and deleting a key revokes it.
- `src/models/api_key.rs`: `ApiKey`, `#[belongs_to] environment`. A secret is `sk_` and
  `str::random(40)`, 43 characters. The table never holds it: `secret_hash` is its
  SHA-256 in lowercase hex, from the `sha2` and `hex` crates as the framework's
  stateless-auth guide does it, and `prefix` its first 8 characters, for telling keys
  apart in a list. `#[serde(skip)]` keeps `secret_hash` out of every page and JSON
  response.
- `ApiKey::issue(&environment, project, name)` creates a key and returns it with its secret, the
  only time the server holds one. `ApiKey::find_by_secret(secret)` hashes what it's
  given and looks the hash up, so any other text, the prefix and the hash included,
  finds nothing. No hook: the secret has to come back to the caller.
  `ApiKeyFactory` makes a `fake.company()` name in a new environment, with the prefix
  and hash of a secret nobody keeps.
- No `Environment::api_keys` relationship: nothing lists one environment's keys.

**Implemented (CQR-238),** built 2026-12-07 in the cycle
[`cqr-238-invite-a-user`](./.cycles/cqr-238-invite-a-user/plan.md):

- The `invitations` table: `id`, `email`, `role` (16 characters), `token_hash` (64
  characters, unique), `invited_by` (nullable foreign key to `users` with
  `null_on_delete`), `expires_at`, nullable `accepted_at` and timestamps. Removing the
  inviter keeps the invitation.
- `src/models/invitation.rs`: `Invitation` with `role: Role`, `#[serde(skip)]
  token_hash`, and `#[belongs_to(foreign_key = "invited_by")] inviter:
  BelongsTo<Option<User>>`, `Option` because the column is nullable.
- `Invitation::issue(email, role, &inviter)` returns the row and the link. The token is
  `str::random(40)`; the table holds its SHA-256 hex only, the API key's pattern
  (CQR-227). `expires_at` is 7 days out.
- `Invitation::is_pending()` is a scope, not accepted and not expired.
  `Invitation::find_pending(token)` hashes the token and applies it.
- `InvitationFactory` makes an editor's invitation to a fake email, 7 days out, with
  `expired()` and `accepted()` states.

**Implemented (CQR-240),** built 2026-12-09 in the cycle
[`cqr-240-add-the-projects-table`](./.cycles/cqr-240-add-the-projects-table/plan.md):

- The `projects` table: `id`, `key` (unique, at most 64 characters), `name` (at most
  100 characters), `description` (nullable text) and timestamps.
- `flags.project_id`, added by a forward migration: a nullable foreign key to
  `projects` with no `on_delete`, so PostgreSQL refuses deleting a project while a flag
  is in it. Every existing flag starts with no project.
- `src/models/project.rs`: `Project`, bound by key with `#[model(route_key = "key")]`,
  with `#[has_many] flags`. `ProjectFactory` makes a slug key, a `fake.company()` name
  and a sentence. No policy yet: CQR-241 adds it with the pages.
- `Flag` gains `project_id: Option<u64>` and `#[belongs_to] project:
  BelongsTo<Option<Project>>`. Unloaded, neither relationship is in the JSON;
  `project_id` always is. The SDK payload is built from `FlagDefinition`, so apps don't
  see it.
- The `projects` seeder adds `checkout` ("Checkout", "Cart, payment and order pages."),
  and `database` runs it before `flags`. The `flags` seeder puts `checkout-redesign` in
  it when it exists, so `db:seed flags` still works alone.

**Implemented (CQR-241),** built 2026-12-09 in the cycle
[`cqr-241-manage-projects`](./.cycles/cqr-241-manage-projects/plan.md):

- `ProjectPolicy` in `src/models/project.rs`: `create`, `update` and `delete`, admins
  only. Reading needs no ability. `HandleInertiaRequests` shares
  `auth.can.manage_projects` from `create`.
- `src/http/handlers/projects.rs`, behind `Authenticate`: `index` serves
  `GET /projects` with `with_count(Project::flags)`, by name; `create` and `store`
  serve `GET /projects/create` and `POST /projects`; `edit`, `update` and `destroy`
  serve `GET /projects/{project}/edit`, `PUT /projects/{project}` and
  `DELETE /projects/{project}`. `NewProject` takes the environment key's rules, with
  `create` reserved, a required name of at most 100 characters and a description of
  at most 1000. `EditProject` has no key field, so a sent key is ignored.
- `destroy` counts the project's flags first. With any, it returns a `project` error,
  "Move or delete its 3 flags first." ("its 1 flag" for one), and deletes nothing; a
  flag added after the count still meets the foreign key.
- `Projects/Index`, `Projects/Create` and `Projects/Edit`, and the `Project` type with
  an optional `flags_count`.

**Implemented (CQR-242),** built 2026-12-09 in the cycle
[`cqr-242-flags-in-projects`](./.cycles/cqr-242-flags-in-projects/plan.md):

- `NewFlag` and `EditFlag` take `project_id: Option<u64>`, checked with
  `exists(Project::id)`: "Choose a project from the list." An empty value is `None`.
  Both fill `Flag`, so a flag's project can change or go on edit, unlike its key and
  type. `flags::create` and `edit` pass `projects` by name; `flags::show` loads
  `Flag::project`.
- `flags::index` takes `Query<FlagFilter>`, a `#[laravel::query]` struct with an
  optional `project` of at most 64 characters. Absent lists every flag; `none` filters
  `project_id` is null; any other key uses `has_where(Flag::project, Project::key.eq(key))`,
  so an unknown key lists nothing without a lookup. The paginator `appends(&filter)`,
  and the page gets `projects` and `filter` too.
- `NewProject` reserves `none` beside `create`, "The keys create and none are
  reserved.", since `?project=none` means no project.
- `components/project-select.tsx` is the forms' Project select. `Flag` in TypeScript has
  `project_id` and an optional `project`.

**Implemented (CQR-243),** built 2026-12-09 in the cycle
[`cqr-243-scope-connections-and-keys`](./.cycles/cqr-243-scope-connections-and-keys/plan.md):

- Two migrations add a nullable `project_id` to `sdk_connections` and to `api_keys`,
  each `constrained()` with no `on_delete`, so the database refuses deleting a project
  something reads. Null means every flag, as for every connection and key from before.
- `SdkConnection` and `ApiKey` have `project_id: Option<u64>` and
  `#[belongs_to] project: BelongsTo<Option<Project>>`; `Project` has
  `#[has_many] sdk_connections` and `api_keys`.
- `flag_definitions::for_environment(environment, project_id)` filters
  `Flag::project_id` to the id when there is one, so a scoped app never sees a flag in
  no project. `Payloads` keeps a payload for each environment and project. The SDK
  handlers ask it for the connection's and `evaluations::store` for the key's (CQR-283,
  CQR-280).
- `NewSdkConnection` and `NewApiKey` take `project_id`, checked with
  `exists(Project::id)`: "Choose a project from the list." An empty value is `None`.
  `EditSdkConnection` doesn't, so a connection's project is fixed, like its
  environment; keys have no edit form. Both `create` pages pass `projects` by name, both
  lists load `project`, and the connection's page and edit form load it too.
- `ApiKey::issue(&environment, project, name)` takes an `Option<&Project>`.
- `projects::destroy` counts flags, SDK connections and API keys, and refuses with the
  ones in use as a sentence: "Move or delete its 3 flags, 1 SDK connection and 1 API
  key first." `projects::edit` loads all three counts.
- `components/project-badge.tsx` is a sky badge with a folder icon and the project's
  name. `SdkConnection` and `ApiKey` in TypeScript have `project_id` and an optional
  `project`; `Project` has optional `sdk_connections_count` and `api_keys_count`.
  `ProjectSelect` takes `none` and `hint`, for "All projects" on these forms.

**Implemented (CQR-244),** built 2026-12-10 in the cycle
[`cqr-244-add-flag-revisions`](./.cycles/cqr-244-add-flag-revisions/plan.md):

- `flag_revisions`: `id`, `flag_id` (cascade), `number` (unique per flag),
  `status` (`draft`, `published` or `discarded`, `string(16)`), `default_value`
  (`jsonb`), `comment`, `created_by` and `published_by` (users, null on delete),
  `published_at` and timestamps. A partial unique index,
  `flag_revisions_one_draft_per_flag`, holds a flag to one draft.
- `flags.published_revision_id` points at the live revision: nullable, since the flag's
  row goes in first, and `no_action_on_delete`, checked at the end of the statement, so
  deleting a flag cascades to the revision it points at. Older published revisions keep
  their status.
- `flag_environments.flag_revision_id` (cascade), unique with `environment_id` in place
  of `(flag_id, environment_id)`. `flag_id` stays, always the revision's flag.
- `targeting_rules.origin_id`, with no foreign key. A `BEFORE INSERT` trigger,
  `targeting_rules_default_origin`, sets it to the new row's `id` when the insert leaves
  it out, so a new rule is its own origin in one statement; a copy keeps the one it's
  given.
- The second migration backfills revision 1, `published`, per flag, points the flag at
  it, gives each row its flag's revision and sets `origin_id = id`. Checked on a scratch
  database seeded at `ca0c51d` plus rows in staging and production: its three payloads,
  and the local database's two, came out byte for byte the same.
- `FlagRevision` and `RevisionStatus` in `src/models/flag_revision.rs`: `flag`,
  `flag_environments`, and `creator` and `publisher` as `BelongsTo<Option<User>>`.
  `Flag` has `published_revision_id`, `published_revision`, `revisions`,
  `live_revision_id()`, an error when the pointer is empty, and `live_rows()`, the
  loaded live revision's rows. It no longer has `flag_environments`, which would
  read every revision's rows. `FlagEnvironment` has a `creating` hook: a row made
  without a revision joins its flag's live one, so factories and older tests keep
  their setup. `TargetingRule` has `#[default] origin_id`.
- `src/actions/revisions.rs`: `create_first(&flag)` publishes revision 1 with the
  flag's default value and points the flag at it with a query update that keeps its
  `updated_at` and fires no event. `src/listeners/flag_revisions.rs` calls it at
  dispatch on `Created<Flag>`; the `flags` seeder, which mutes events, calls it
  itself. `flags::store` then names the user as revision 1's creator and publisher,
  in the same transaction.
- Reads of live state go through the published revision: `for_environment` loads
  `Flag::published_revision`, its rows in the environment and their rules, four
  queries; `flags::index` loads `published_revision` with its rows for the badges;
  `flags::show` passes `live`, the published revision with its rows and rules;
  `flags::evaluations::store` evaluates `live_rows()`.
- Writes still land in the live revision until CQR-245 sends them to drafts: the
  toggle upserts on `(flag_revision_id, environment_id)`, `rules::store` finds or
  creates the live revision's row, `ensure_rule_of` 404s a rule of another revision,
  and `flags::update` writes the default value to the flag and the live revision in
  one transaction.
- TypeScript: `RevisionStatus` and `FlagRevision`; `Flag` has
  `published_revision_id` and an optional `published_revision` in place of
  `flag_environments`; `FlagEnvironment` has `flag_revision_id`; `TargetingRule` has
  `origin_id`. `Flags/Show` reads its rows from `live`, `enabledEnvironmentIds` from
  `flag.published_revision`.

**Implemented (CQR-245),** built 2026-12-10 in the cycle
[`cqr-245-send-changes-to-drafts`](./.cycles/cqr-245-send-changes-to-drafts/plan.md):

- `src/actions/revisions.rs` adds `open_draft(&flag)`, `current(&flag)` (the open draft,
  or the live revision), `draft(&flag, &user)` and `copy_in(&revision, &environment,
  &rule)`. `draft` locks the flag's row, returns the open draft, or opens one: the next
  number, the live default value, `created_by` the user, and copies of the live rows and
  their rules with `origin_id`s kept. `copy_in` checks the URL's rule is this flag's in
  that environment, in any revision, then finds the rule with its origin in the
  revision's row there, or 404s. `FlagRevision::find_with_rows(id)` loads a revision's
  rows by id and their rules in order.
- Every write under `flags::environments` runs in `db::transaction`: `draft`, then the
  toggle's upsert on `(draft, environment)`, `rules::store` on the draft's row, and
  `update`, `destroy`, `position::update` and `rollout::update` on `copy_in(&draft, ..)`.
  A 404 after the draft opened rolls it back. `ensure_rule_of` is gone.
- `flags::update` saves description and project at once and sends the default value to
  the draft only when it differs from `current`'s; `flags::edit` passes `current`'s
  value as `default_value`. CQR-268 moved the default value to
  `flags::default_value::update`.
- `FlagPolicy::update_environment` is gone: every write needs `FlagPolicy::update`, in
  protected environments too. `changeable_environments` and the page's lock went with
  it; a protected environment shows a zinc "Protected" badge.
- `sdk_payloads`: `bump_on!` keeps `Flag` and `Environment`. Row and rule events go
  through `bump_if_live_on!`, which bumps only when the row's revision is its flag's
  `published_revision_id`. The toggle no longer bumps by hand.
- `flags::revisions::destroy` takes `DELETE /flags/{flag}/revisions/{flag_revision:number}`,
  the custom key scoping the revision to the flag. It needs `FlagPolicy::update` and sets
  a draft's status to `discarded` with a conditional update; anything else is a 404.
  Since CQR-274 its transaction starts with `revisions::lock(&flag)`, as every other write
  to a draft does. A publish of the same draft then waits and gets the 404, and an edit
  waits and opens the next draft.
- `revisions::diff(&from, &to)` compares two `Snapshot`s, plain data built from a
  loaded revision, and lists `Change`s: the default value, switches (no row is off with
  no rules), and rules by `origin_id`, added, removed, edited, with a new rollout, or
  moved, where moves are the shared rules outside a longest common subsequence.
  `TargetingRule::rollout()` builds the `Rollout` that `flag_definitions` used to.
- `flags::show` passes `draft` (or null) and `changes`, the diff's length. `Flags/Show`
  shows an amber banner, "Draft revision 2 · 1 change · not live yet" with Discard behind
  a dialog, and Draft and Live tabs, a `tablist` of two buttons. The Live tab shows
  badges and no controls. The default value and "Everyone else gets" read the shown
  revision. CQR-266 moved the banner to `FlagLayout`, and the tabs became `?view=live`.
- `EvaluateFlag` takes an optional `revision` number, which the form sends for the shown
  tab; `definition(key, default_value, row)` takes the revision's default value.
  `TestAttributes` keeps the number its results ran on and hides them on the other tab.
- The flag edit form and the rule pages say a save changes the draft; the rule delete
  dialog no longer says it can't be undone.

**Implemented (CQR-246),** built 2026-12-10 in the cycle
[`cqr-246-review-and-publish`](./.cycles/cqr-246-review-and-publish/plan.md):

- `revisions::reached(&to, &changes)`: the environment ids the changes touch, through
  `Change::environment_id()`, plus every environment where `to` is on when the default
  value changes. `revisions::review(&flag, &revision)` returns a `Review`: the live
  revision, the changes against it, and the protected environments reached.
- `FlagPolicy::publish(user, flag, protected: &[Environment])` passes admins, and
  editors when `protected` is empty. A new default value reaches every protected
  environment the draft has on, which closes CQR-236's default value gap.
- `revisions::publish(&flag, &revision, &user, comment)` runs in `db::transaction`: it
  locks the flag's row, 404s unless the revision is still a draft, sets it `published`
  with `publisher`, `published_at` and the comment, then points the flag at it and
  copies its default value in one model update, whose `Updated<Flag>` is the one bump.
- `flags::revisions::publications::store` takes `POST
  /flags/{flag}/revisions/{flag_revision:number}/publications`. `PublishRevision`
  (`comment`, at most 1,000 characters) authorizes `FlagPolicy::update`; then a
  non-draft is a 404, an empty diff a 422, and `FlagPolicy::publish` a 403. It flashes
  `published` with the number. Since CQR-273 all of this runs in one transaction that
  starts with `revisions::lock(&flag)`. Every write to a draft takes the same lock, so a
  change that lands while a publish waits is reviewed, authorized, recorded and sent to
  webhooks like the rest.
- `flags::revisions::show` takes `GET /flags/{flag}/revisions/{flag_revision:number}`
  and passes the revision with its `creator`, `live_number`, `changes`, every
  environment, and `blocked_by`, the protected keys that keep this user from
  publishing. Since CQR-266 the open draft is at `flags::draft::show`, and this page
  shows past revisions only. CQR-270 replaced the layout and components below.
- `Flags/Revisions/Show`: the number with `RevisionStatusBadge`, who opened it, the
  default value, then each environment with "Unchanged" or its changes as sentences with
  a colored left border, struck-through before and green after. For a draft and someone
  who changes flags: a Comment field, Discard and Publish, disabled with `blockedMessage`
  ("An admin has to publish changes to production") when `blocked_by` isn't empty, or
  "There's nothing to publish" with Discard alone.
- Shared components: `components/rule-sentence.tsx` (`RuleSentence`, `ServedValue`,
  `Parts`), `components/discard-draft.tsx` and
  `components/revision-status-badge.tsx`. `lib/revision-changes.ts` has
  `changesByEnvironment`, `defaultValueChange`, `rolloutText` and `blockedMessage`.
  TypeScript adds `Rollout`, `RuleState` and `Change`, `FlagRevision.creator`, and the
  `published` flash.
- The flag page's banner links "Review and publish" (viewers get "Review changes"), and
  after a publish a green notice reads "Published revision 3. Apps get it within a few
  seconds." It said "on their next request" until CQR-285.

**Implemented (CQR-247),** built 2026-12-10 in the cycle
[`cqr-247-history-and-restore`](./.cycles/cqr-247-history-and-restore/plan.md):

- `revisions::base_of(&flag, &revision)`: the newest `published` revision numbered
  below it, or none. Every publish makes the next number live, so the newest published
  revision is the live one and an open draft's base is live. `Review` carries `base:
  Option<FlagRevision>` in place of `live`; with no base, `Snapshot::first` (nothing on,
  the same default value) makes revision 1 list what it set up.
- `revisions::summarize(&changes, &keys)`: one line, "default value changed · staging:
  switched on · production: 2 rules changed", every rule change counted once, and
  environments missing from `keys` left out; no changes read "No changes".
- `flags::revisions::index` takes `GET /flags/{flag}/revisions`. It loads every revision
  with `creator`, `publisher`, rows and rules in one eager load, walks them oldest first
  summarizing each against the newest published one before it ("Created" for the
  first), and sends lean `HistoryRow`s newest first: id, number, status, comment,
  creator and publisher names, dates and the summary.
- `revisions::restore(&flag, &revision, &user)` locks the flag, 409s with a draft open,
  and opens a draft copied from the revision. `draft`, `restore` and `publish` share
  `lock`; `draft` and `restore` share `open_copy`, which keeps `origin_id`s.
- `flags::revisions::restorations::store` takes `POST
  /flags/{flag}/revisions/{flag_revision:number}/restorations`, needs
  `FlagPolicy::update`, 404s anything but a published revision that isn't live, and
  redirects to the new draft's review. `flags::revisions::show` adds `base`,
  `restorable` and `open_draft`.
- `Flags/Revisions/Index`, a list since CQR-271: a table of number (linking to the review), status badge,
  who made and published it ("Unknown" when nobody is named), the date, the comment and
  the summary; names, comments and summaries wrap. `Flags/Revisions/Show` says what it
  compares with ("live", "published before it", or "The flag's first revision."), shows
  "Restore this revision" on a past published revision, or "Discard the open draft
  first" linking to the draft, and leaves out a name nobody has. `RevisionStatusBadge`
  takes any `{ id, status }`.
- The flag page reads "Checkout · Live: revision 4", the number linking to the history.

**Implemented (CQR-248),** built 2026-12-10 in the cycle
[`cqr-248-record-audit-events`](./.cycles/cqr-248-record-audit-events/plan.md):

- `audit_events`: `id`, `user_id` (nullable, null on delete), `user_name`, `action`
  (64), `subject_type` (32), `subject_id` (no foreign key), `subject_label`, `details`
  (`jsonb`) and `created_at` alone, indexed on `created_at` and `(subject_type,
  subject_id)`. `AuditEvent` has `#[belongs_to] user`; nothing updates or deletes a
  row.
- `src/actions/audit.rs`: `record(&user, action, &subject, details)` inserts with the
  user's id and name and `created_at` now, on the caller's connection, so inside a
  transaction it commits or rolls back with the write. `Audited::subject()`, written
  for seven models by an `audited!` macro, names the subject: the key for flags,
  environments and projects, the name for connections, keys and users, the email for
  invitations. `changes().field(name, &from, &to)` builds `{"name": {"from", "to"}}`
  from the fields that differ.
- Every admin write records inside a `db::transaction`, added where a handler had
  none: `flag.created` (type and default value), `flag.updated` (changed description
  and `project_id`; nothing when only the default value changes), `flag.deleted`;
  `revision.opened` from `revisions::draft`, `revision.discarded`,
  `revision.published` (number, comment, summary; the handler wraps `publish`, which
  nests as a savepoint) and `revision.restored` (the new number and the restored one),
  all with the flag as subject; `environment.*` (description, protected),
  `sdk_connection.*` (environment and project keys on create, name), `project.*`
  (name, description), `api_key.created` (environment and project keys) and
  `api_key.deleted`; `user.role_changed` and `user.removed`, by the admin;
  `invitation.created` and `invitation.revoked` (role), and `invitation.accepted` by
  the new user. An update that changes nothing records nothing. Secrets, tokens and
  password hashes never reach `details`.

**Implemented (CQR-249),** built 2026-12-10 in the cycle
[`cqr-249-audit-log-page`](./.cycles/cqr-249-audit-log-page/plan.md):

- `src/http/handlers/audit_events.rs`: `index` takes `GET /audit-log` behind
  `Authenticate`, for every role. `AuditFilter` (`#[laravel::query]`) has `user`,
  `subject` and `flag`; `flag` matches `subject_type = 'flag'` and the label, since a
  flag's key never changes, so a deleted flag's events still turn up. Newest first by
  `id`, `paginate(50)`, `appends` the filter. The page also gets `users` by name and
  `links`, event id to URL for subjects that still exist: one `existing!` query per
  subject type on the page. A flag links to its page, a connection to its page, a
  project to `/flags?project={key}`, an environment to `/environments`, a key to
  `/api-keys`, and a user or invitation to `/users` for admins only.
- `flags::show` adds `recent_events`: the flag's last five, by `subject_id`. They are on
  `flags::revisions::index` since CQR-266.
- `lib/audit-events.ts`: `describeEvent(event, { subject })` returns `EventPart`s, the
  actor first and the subject marked; flag, environment and project labels read as
  code. With `subject: false` flag and revision sentences leave the flag out.
  `subjectTypes` labels the select. `components/event-sentence.tsx` renders the parts
  and links the subject. TypeScript adds `AuditEvent`.
- `AuditLog/Index`: the user and subject selects, each keeping the other filters, a
  "Showing `key` only. Show every flag" line for `?flag=`, the sentences with their
  time, the shared `Paginator`, and an empty state for no events or none matching.
  Audit log is last in the sidebar, with a clock icon, for every role. `Flags/Show`
  ends with Recent changes and "See all in the audit log".

**Implemented (CQR-250),** built 2026-12-10 in the cycle
[`cqr-250-add-the-saved-groups-table`](./.cycles/cqr-250-add-the-saved-groups-table/plan.md):

- The `saved_groups` table: `id`, `key` (unique, at most 64 characters), `name` (at
  most 100 characters), `description` (nullable text), `kind` (at most 16 characters),
  `attribute` (default `id`), `ids` and `conditions` (`jsonb`, both default `[]`) and
  timestamps. A group fills one list and leaves the other empty.
- `src/models/saved_group.rs`: `SavedGroup`, bound by key, with `kind: GroupKind`
  (`ids` or `conditions`, snake case like `ValueType`), `ids: Json<Vec<String>>` and
  `conditions: Json<Vec<Condition>>`, the rules' own `Condition`. `attribute`, `ids`
  and `conditions` are `#[default]`, so a group of one kind is created without the
  other's list. Not revisioned. Rules name a group by key since CQR-252.
- `SavedGroupPolicy`: `create`, `update` and `delete` through `User::can_edit`, so
  editors and admins write and everyone reads. No route uses it until CQR-251.
- `SavedGroupFactory`: a slug key, a company name, a sentence, and three consecutive
  `u_` IDs on `id`. `ids()` states the kind; `conditions()` swaps to `email` contains
  `@example.com` with no IDs.
- The `saved_groups` seeder adds `beta-testers` ("Beta testers", `u_1` to `u_5` on
  `id`) and `internal-staff` ("Internal staff", `email` contains `@example.com`), and
  `database` runs it after `projects`.

**Implemented (CQR-251),** built 2026-12-11 in the cycle
[`cqr-251-manage-saved-groups`](./.cycles/cqr-251-manage-saved-groups/plan.md):

- `src/http/handlers/saved_groups.rs`, behind `Authenticate`: `index` serves
  `GET /saved-groups` by name as `GroupSummary` rows, with `id_count` and
  `condition_count` in place of the lists; `create` and `store` serve
  `GET /saved-groups/create` and `POST /saved-groups`; `edit`, `update` and `destroy`
  serve `GET /saved-groups/{saved_group}/edit`, `PUT /saved-groups/{saved_group}` and
  `DELETE /saved-groups/{saved_group}`. Every role reads the list and the edit page;
  the form and the writes go through `SavedGroupPolicy`.
- `NewSavedGroup` takes the project key's rules with only `create` reserved, a name
  and description, a `kind`, an `attribute` with the rule attribute's rules,
  `required_if(kind, "ids")`, the ID box's text and up to 20 `NewCondition`s, the rule
  form's own input. `EditSavedGroup` has no `key` or `kind`, so neither can change.
- `members` splits the text on lines and commas, trims, and drops blanks and repeats
  in first order, then refuses none ("Enter at least one ID."), more than 10,000
  ("Enter at most 10,000 IDs. This list has 10,001.") and an ID over 255 characters.
  A condition group needs one condition: "Add at least one condition." The other
  kind's list is saved empty, and a condition group keeps `attribute` at `id`.
- `SavedGroup::uses` returns `GroupUse { flag, environment, live, draft }`, by flag key
  then environment id: one query over `targeting_rules` joined to `flag_environments`,
  `flag_revisions`, `flags` and `environments`, for live revisions and open drafts,
  whose `conditions` hold `{"operator": …, "values": [key]}` for one of the four
  group operators, through `json_contains`. They were strings in `GROUP_OPERATORS`
  until CQR-252 made them `Operator::GROUPS`, and the tests now write those rules
  through the model.
- `destroy` refuses on `saved_group` while `uses` isn't empty: "Remove the rules that
  use it first: checkout-redesign in production, live." Writes record
  `saved_group.created` (`{"kind"}`), `saved_group.updated` (name, description,
  attribute and conditions as from and to, the IDs as `{"added", "removed"}` through
  the new `audit::Changes::insert`, nothing when nothing changed) and
  `saved_group.deleted`. `SavedGroup` joins `audited!` as `saved_group`, labelled by
  key, and the log links an existing group's events to its edit page for every role.
- `HandleInertiaRequests` shares `manage_saved_groups` from `SavedGroupPolicy::create`.
- `components/condition-editor.tsx`: `ConditionEditor` and `useConditionRows`, moved
  out of `TargetingRuleForm`, with a `readOnly` mode. The list's own error renders as a
  plain alert, since Catalyst's `ErrorMessage` throws outside a `Field`.
- `components/saved-group-form.tsx` serves both pages; `lib/saved-groups.ts` has
  `idsFromText`, the server's split for the live count, `groupSize` and `MAX_IDS`.
  TypeScript adds `SavedGroup`, `GroupKind`, `GroupSummary` and `GroupUse`.

**Implemented (CQR-252),** built 2026-12-11 in the cycle
[`cqr-252-evaluate-saved-groups`](./.cycles/cqr-252-evaluate-saved-groups/plan.md):

- `Operator` gains `InGroup`, `NotInGroup`, `MatchesGroup` and `NotMatchesGroup`, in
  `Operator::GROUPS`, with `names_a_group()`. Each takes one value, the group's key,
  through the rule form's existing one-value check. A group's own conditions refuse
  them: "A group's conditions can't use another group."
- `SavedGroup::definition()` gives what evaluation reads, by kind. How rules evaluate
  groups is under Evaluation.

**Implemented (CQR-253),** built 2026-12-11 in the cycle
[`cqr-253-use-saved-groups-in-rules`](./.cycles/cqr-253-use-saved-groups-in-rules/plan.md):

- `Operator::group_kind()` gives the kind a group operator's value must name, and
  `reads_attribute()` is false for `matches_group` and `not_matches_group`.
  `Condition::group_key()` returns a group operator's key, which
  `flag_definitions::saved_groups` reads too.
- On `NewCondition`, `AttributeRequired` and `HasValues` replace `required`: implicit
  rules that read the item's operator, so the two `matches` operators need no attribute
  and an empty group select says "Choose a group." `FitsOperator` then looks the key
  up: "No saved group has the key old-testers.", "Choose an ID group." or "Choose a
  condition group." `From<NewCondition>` saves the `matches` operators with an empty
  attribute, whatever was sent.
- `GroupSummary::all()` sends every group, by name, to the groups list and, since CQR-269
  put the rule form there, to the flag page as `saved_groups`.
- `ConditionEditor` takes optional `groups`. With them, as `TargetingRuleForm` passes
  them, the operator select adds a "Saved groups" option group with the four, and a
  group operator's value is a select of that kind's groups, "Choose a group" first.
  Picking an ID group copies its attribute into the row. The `matches` operators hide
  the attribute field and send it empty; the row keeps the text in case the operator
  changes back. A value carries over only between operators of the same kind. The
  saved group form passes no groups, so it never offers them.
- `describeCondition(condition, groups)` reads "`id` is in group Beta testers (5 IDs)"
  and "the user matches group Internal staff", the name linking to the group's page
  through `SentencePart.href`. A key with no summary reads as code. `RuleSentence`
  takes `groups`; only `Flags/Show` passed them, so the review page reads keys. The rule
  card calls `describeCondition` itself since CQR-267.

**Implemented (CQR-255),** built 2026-12-11 in the cycle
[`cqr-255-add-the-attributes-table`](./.cycles/cqr-255-add-the-attributes-table/plan.md):

- The `attributes` table: `id`, `key` (unique, at most 64 characters, dots allowed),
  `data_type` (at most 16 characters), `enum_values` (`jsonb`, default `[]`),
  `description` (nullable text), `identifier` and `archived` (both default `false`)
  and timestamps.
- `src/models/attribute.rs`: `Attribute`, bound by key, with `data_type: DataType`
  (`string`, `number`, `boolean` or `enum`, snake case like `ValueType`) and
  `enum_values: Json<Vec<String>>`, in order. `enum_values`, `identifier` and
  `archived` are `#[default]`. Nothing reads the schema yet, and evaluation never
  will: it guides the admin only.
- `AttributePolicy`: `create`, `update` and `delete` through `User::can_edit`, so
  editors and admins write and everyone reads. `/attributes` uses it since CQR-256.
- `AttributeFactory`: a slug key, a sentence, a string by default. `string()`,
  `number()`, `boolean()` and `enumeration(values)` set the type, and `identifier()`
  and `archived()` the two flags.
- The `attributes` seeder adds `id` (string, identifier), `email`, `country`, `plan`
  (enum: `free`, `pro`, `enterprise`) and `age` (number), each with a one-line
  description, and `database` runs it after `saved_groups`.

**Implemented (CQR-256),** built 2026-12-11 in the cycle
[`cqr-256-manage-attributes`](./.cycles/cqr-256-manage-attributes/plan.md):

- `AttributeUse { rules, groups }` in `src/models/attribute.rs`. `AttributeUse::all`
  maps every attribute key named anywhere to its count, in two reads: the rules of
  live revisions and open drafts, joined through `flag_environments`,
  `flag_revisions` and `flags`, each counted once by `origin_id`, naming the
  attributes of conditions whose operator reads one and the hash attribute of a
  rollout; and every saved group, naming an ID group's attribute and a condition
  group's condition attributes, once per group. `AttributeUse::of(key)` reads one.
  Keys nobody declared count too, so CQR-257 can flag them.
- `src/http/handlers/attributes.rs`, behind `Authenticate`: `index` serves
  `GET /attributes` by key as `AttributeRow`s, the model and its `AttributeUse`
  flattened into one object; `create` and `store` serve `GET /attributes/create` and
  `POST /attributes`; `edit`, `update` and `destroy` serve
  `GET /attributes/{attribute}/edit`, `PUT /attributes/{attribute}` and
  `DELETE /attributes/{attribute}`. A dotted key binds in every route. Every role
  reads the list and the edit page; the form and the writes go through
  `AttributePolicy`.
- `NewAttribute`: a key of at most 64 characters, a letter or `_` then letters,
  digits, `_`, `-` or `.`, `create` reserved, unique; a required `data_type`; the
  values textarea's text; a description of at most 1,000 characters; and
  `identifier`, `#[serde(default)]` since an unticked switch isn't sent.
  `EditAttribute` has no `key` or `data_type`, so neither can change, and an
  `archived: Option<bool>` that only Archive and Unarchive send, so a form save never
  unarchives.
- `enum_values` splits the text on lines, trims, and drops blanks and repeats in
  first order, then refuses none ("Enter at least one value."), more than 100 and a
  value over 100 characters. Other types save `[]`, whatever was sent.
- `destroy` refuses on `attribute` while the attribute has uses: "1 rule and 1 saved
  group use it. Archive it instead." Writes record `attribute.created`
  (`{"data_type"}`), `attribute.updated` (description, values and identifier as from
  and to, nothing when nothing changed), `attribute.archived`,
  `attribute.unarchived` and `attribute.deleted`. `Attribute` joins `audited!` as
  `attribute`, labelled by key, and the log links an existing attribute's events to
  its edit page for every role.
- `HandleInertiaRequests` shares `manage_attributes` from `AttributePolicy::create`.
- `components/attribute-form.tsx` serves both pages: the key and data type are inputs
  on create and fixed on edit, and the values textarea shows only for an enum.
  `components/data-type-badge.tsx` colors a type as the flag type badge does, enum in
  teal. `lib/attributes.ts` has `describeUse`, "3 rules, 1 group". TypeScript adds
  `DataType`, `Attribute`, `AttributeUse` and `AttributeRow`.

**Implemented (CQR-257),** built 2026-12-11 in the cycle
[`cqr-257-build-rules-from-attributes`](./.cycles/cqr-257-build-rules-from-attributes/plan.md):

- The schema is the unarchived attributes, `Attribute::schema()`, by key. While it's
  empty, rules and groups take any attribute name, as in v1. Evaluation, the payload
  and the SDK don't read it.
- `DataType::operators` holds the table: string `equals`, `not_equals`, `in`,
  `not_in`, `contains`; number the same without `contains` plus the four
  comparisons; boolean `equals` and `not_equals`; enum `equals`, `not_equals`, `in`
  and `not_in`. `Attribute::allows` adds `in_group` and `not_in_group` for an
  identifier and always the condition group pair, which reads no attribute.
  `Attribute::value_error` checks a number with `evaluation::number`, a boolean as
  `true` or `false`, and an enum value against its list.
- Four custom rules in `rules.rs`, each loading the schema and passing while it's
  empty: `InSchema` on a condition's `attribute` ("plan_tier isn't in the attribute
  schema.", archived included), `OperatorFits` on its `operator` ("Choose an operator
  that fits a number.", or "Only an identifier attribute can be in an ID group."),
  `ValuesFit` on its `values` after `FitsOperator`, and `IsIdentifier` on the hash
  attribute and both group inputs' `attribute` ("Choose an identifier attribute."),
  skipped when a `kind` beside it isn't `ids`. `NewCondition` serves the group inputs,
  so a condition group's conditions get the same checks.
- Attribute names take dots: the condition, hash attribute and group attribute
  regexes are `\A[A-Za-z_][A-Za-z0-9_.-]*\z`.
- `attributes`, the schema, joins the props of both group forms and the flag page.
- `lib/attribute-operators.ts` mirrors the table: `typeOperators` and `operatorsFor`.
  `ConditionEditor` takes `attributes`: with some, each row's attribute is a select
  ("plan · enum") with the attribute's description, the operator select lists what it
  allows, and the value is a true or false select, an enum's select or a checkbox per
  value for `in` and `not_in`, or a decimal input. A saved name, operator or value
  outside them stays as one more option, so the server names the problem.
  `components/identifier-field.tsx` is the identifier select for "Bucket users by"
  and an ID group's attribute.
- `strayAttributes` in `lib/attributes.ts` lists a rule's attributes outside the
  schema, and `Flags/Show` notes each under the rule.

**Implemented (CQR-258),** built 2026-12-11 in the cycle
[`cqr-258-fill-test-attributes`](./.cycles/cqr-258-fill-test-attributes/plan.md):

- No server change: `POST /flags/{flag}/evaluations` still takes `attributes` as a
  JSON object's text, and evaluation reads every value as text, so a number or boolean
  matches as its string did.
- `lib/test-attributes.ts`: `attributesFromFields(schema, fields)` sends each filled
  field typed, in the schema's order, a number as a `Number`, a boolean as `true` or
  `false`, leaving out empty fields and ones their input can't produce.
  `fieldsFromAttributes(schema, object)` reads a JSON object back into fields, and
  keeps in `left` the keys the schema lacks and values their field can't show, such
  as an enum value outside its list.
- `components/test-attributes-input.tsx`, `TestAttributesInput`, is the input inside
  `TestAttributes`' form. With an empty schema it is v1's uncontrolled textarea. With
  one, two tabs: Fields, a typed field per attribute posting their object through a
  hidden `attributes` input, and Edit as JSON, a controlled textarea filled from the
  fields plus the keys left over. Switching back reads the JSON into the fields and
  names what it left; text that isn't a JSON object keeps the fields. A field's value
  wins over a left key of the same name. Switching calls the form's
  `clearErrors('attributes')`, since the server's error belongs to the other input.
  The page's kept state carries the fields and the JSON text through the redirect.

**Implemented (CQR-261),** built 2026-12-11 in the cycle
[`cqr-261-add-webhooks`](./.cycles/cqr-261-add-webhooks/plan.md):

- The `webhooks` table: `id`, `name` (at most 100 characters), `url` (text),
  `environment_id` (nullable, cascading on delete; null hears every environment),
  `events` (`jsonb`, default `[]`), `secret` (text), `enabled` (default `true`) and
  timestamps.
- `src/models/webhook.rs`: `Webhook` with `events: Json<Vec<WebhookEvent>>` and
  `#[serde(skip)] secret: Encrypted<String>`, so the column holds ciphertext under the
  app key and no JSON carries the secret; the server reads it back to sign deliveries.
  `#[belongs_to] environment`. `WebhookEvent` is `flags.published` or
  `saved_group.updated` by its Serde names, deriving `Enum` so a validated field can
  take it, with `WebhookEvent::ALL` in that order. `Webhook::new_secret()` is `whsec_`
  and 32 letters and digits. `WebhookPolicy`: `view_any`, `create`, `update` and
  `delete`, admins only. `WebhookFactory`: a company name, a `fake.url()` and
  `/hooks/flags`, `flags.published`, a new secret, enabled, every environment.
- `src/http/handlers/webhooks.rs`, behind `Authenticate` and `WebhookPolicy`: `index`
  on `GET /webhooks` by name with environments; `create` and `store` on
  `GET /webhooks/create` and `POST /webhooks`; `show` on `GET /webhooks/{webhook}`,
  sending the decrypted `secret` as its own prop; `edit`, `update` and `destroy` on
  `GET /webhooks/{webhook}/edit`, `PUT` and `DELETE /webhooks/{webhook}`. The forms get
  `environments` by id and `events`. `webhooks/secrets.rs`'s `update` on
  `PUT /webhooks/{webhook}/secret` replaces the secret and flashes `secret_rotated`.
- `NewWebhook` and `EditWebhook`, the second authorizing with `route("webhook")`: a
  name of at most 100 characters; a URL of at most 2,048 that `url` accepts and
  `LocalOrHttps` passes, https or http to `localhost` or `127.0.0.1` by the `url`
  crate's parse, else "The URL must use https, except http://localhost and
  http://127.0.0.1."; an `environment_id` that exists, or "Choose an environment from
  the list."; `events`, `#[serde(default)]`, required as "Choose at least one event."
  and distinct, an unknown one reported under `events.0`; and `enabled`,
  `#[serde(default)]` since an unticked switch isn't sent.
- Writes record `webhook.created` (`{"url", "environment", "events", "enabled"}`, the
  environment by key), `webhook.updated` (name, URL, environment, events and enabled
  as from and to, nothing when nothing changed), `webhook.secret_rotated` and
  `webhook.deleted` (both `{}`), never the secret. `Webhook` joins `audited!` as
  `webhook`, labelled by name, and the log links an existing webhook's events to
  `/webhooks/{id}` for admins only, beside users and invitations.
- `HandleInertiaRequests` shares `manage_webhooks` from `WebhookPolicy::view_any`. The
  sidebar's `adminOnly` became `can`, naming the ability that shows an item, for
  Users and Webhooks.
- `components/webhook-form.tsx` serves Create and Edit; `eventDescriptions` gives each
  event its line on the form and the page. `Webhooks/Show` holds `RotateSecret` and the
  rotated notice, and `Webhooks/Edit` holds `DeleteWebhook`.
- Deliveries came with CQR-262, below.

**Implemented (CQR-262),** built 2026-12-11 in the cycle
[`cqr-262-deliver-webhooks`](./.cycles/cqr-262-deliver-webhooks/plan.md):

- The `webhook_deliveries` table: `id`, `webhook_id` (cascading on delete),
  `event` (32 characters), `event_id` (64), `attempt`, `status_code` (nullable),
  `error` (text, nullable), `duration_ms` and `created_at`, indexed on
  `(webhook_id, id)`. One row per attempt.
- `src/models/webhook_delivery.rs`: `WebhookDelivery`, `#[belongs_to] webhook`, and
  `WebhookDeliveryFactory`, a 200 in 120 ms to `flags.published` on attempt 1.
  `Webhook` gains `#[has_many] deliveries`, `WebhookEvent::name()` and
  `Webhook::signature(secret, id, timestamp, body)`: Standard Webhooks' `v1,` and the
  base64 HMAC-SHA256 of `{id}.{timestamp}.{body}`, keyed by the base64 decoding of the
  text after `whsec_`, so the 32 letters and digits make a 24-byte key. The `hmac`
  0.13 and `base64` 0.22 crates sign, since the framework's HMAC only writes hex. A
  unit test checks the spec's own example.
- `src/jobs/deliver_webhook.rs`: `DeliverWebhook { webhook, event, event_id, body }`,
  job `webhooks.deliver`, 5 tries. Each attempt posts `body` as `application/json`
  with `webhook-id` (the event id), `webhook-timestamp` (now, in seconds) and
  `webhook-signature` under the webhook's secret as reloaded for that attempt, so a
  Rotate between attempts signs with the new one, and a 10-second timeout. It records
  a `WebhookDelivery` with the status, or no status and "Timed out after 10 seconds"
  or the client's error. A 2xx ends it; else it's released after 1 minute, 5 minutes,
  30 minutes and 2 hours, then failed with "Gave up delivering {event} to webhook {id}
  after 5 attempts: ...". A disabled webhook's job deletes itself unless it's a
  `ping`, and a deleted webhook's job is dropped by the queue. Since CQR-282 the worker
  runs ten jobs at a time, with `queue:work --concurrency=10`, so a receiver that never
  answers doesn't hold up the others. `README.md` has the command, and `npm run dev` and
  the load tests use it too. Two events for one webhook can now arrive out of order.
- `src/actions/webhooks.rs` builds the bodies and queues one job per webhook, all
  sharing the event's `msg_` and 24-character id, from inside the caller's transaction,
  so they go out after the commit and not at all after a rollback. Every body has
  `id`, `event` and `occurred_at` (RFC 3339).
  - `published`, called by `publications::store` after `revisions::publish` and the
    audit event: one `flags.published` per environment the revision reaches, to the
    enabled webhooks hearing it for that environment or for all, with
    `environment.key`, `flag.key` and `value_type`, `revision.number`, `comment`,
    `published_by` and that environment's `summary`, and `changes` without their
    `environment_id`. `revisions::by_environment` groups the changes by the
    environments they reach, a new default value reaching every enabled one;
    `reached` is its keys, and `Review` carries it as `reaching`.
  - `group_changed`, called by the saved group `store`, `update` (only when something
    changed) and `destroy`: `saved_group.updated` to every enabled webhook hearing it,
    whatever its environment, with the group's `key`, `name`, `kind` and `change`
    (`created`, `updated` or `deleted`), never its IDs or conditions.
  - `ping`: `{"webhook": {"name"}}` to one webhook, returning the event id.
- `webhooks/pings.rs`'s `store` on `POST /webhooks/{webhook}/pings`, behind
  `WebhookPolicy::update`, queues a `ping`, flashes `ping` with its event id and
  redirects to the page. Not audited. `show` adds `deliveries`, the newest 20 by id.
- `Webhooks/Show` has Send test, a notice while the flash is there, and a Deliveries
  table. A new `ping` flash starts `usePoll` reloading only `deliveries` every 2
  seconds for 10 seconds.

**Implemented (dashboard cycle),** built 2026-12-17 in the cycle
[`dashboard`](./.cycles/dashboard/plan.md):

- The `reader_usage` table: `id`, `sdk_connection_id` and `api_key_id`, both nullable and
  cascading on delete, with a check keeping exactly one, then `hour`, `requests` and
  `unchanged`, big integers. Unique on each reader with the hour, indexed on `hour`.
  `ReaderUsage` and its factory are in `src/models/reader_usage.rs`. `sdk_connections` and
  `api_keys` gain a nullable `last_used_at`.
- `count_reader_usage`, in `src/http/middleware/reader_usage.rs`, sits on
  `GET /api/sdk/{client_key}`, where it sees the final status, 304s included. It also sits
  on `POST /api/evaluations` inside `Authenticate`, so a rejected key never reaches it. Each
  handler names its reader with `ReaderId::name`, a hidden context value. `UsageCounts`, a
  singleton, adds the counts up in memory per reader and hour, so a request makes no extra
  query.
- The `flush-reader-usage` tick writes them every 10 seconds on servers, and once more on
  shutdown. It upserts each hour's row, adding to it, skips readers deleted since, and moves
  `last_used_at` forward through `db::table`. Since CQR-285 it writes everything in one
  transaction, and when that fails the counts go back into memory for the next flush. A daily
  `reader_usage::prune` deletes hours older than 30 days.
- The `open_streams` table: `process` (32 characters), `sdk_connection_id` (cascading),
  `streams` and `updated_at`, unique on `(process, sdk_connection_id)`, with no model.
  `PayloadWatch` names its process with a random 16-character id and counts streams per
  connection through an `OpenStream` guard that each stream holds. The `record-open-streams`
  tick upserts the counts every 10 seconds and deletes the process's rows for connections
  with none open. `open_streams::count_in(environment)` sums the rows updated in the last 30
  seconds, and a daily `open_streams::prune` deletes rows a day old.

## Evaluation

**Implemented (CQR-214),** built 2026-12-05 in the cycle
[`cqr-214-evaluate-a-flag-for-a-users-attributes`](./.cycles/cqr-214-evaluate-a-flag-for-a-users-attributes/plan.md):

- `src/evaluation.rs`: `evaluate(&FlagDefinition, &Map<String, Value>) -> Evaluation`.
  No database and no async. Callers build the input from loaded rows. A third input,
  `&SavedGroups`, came with CQR-252.
- `FlagDefinition` holds `key` (since CQR-221), `enabled`, `default_value` and `rules`,
  in position order. `RuleDefinition` holds a rule's `id`, `conditions`, optional
  `rollout` (since CQR-221) and `value`. A flag with no
  `flag_environments` row in an environment is `enabled: false` there. Both serialize,
  so feature 5's payload can reuse the shape.
- Order: off serves no value. Otherwise the first rule whose conditions all match
  serves its value, and a rule with no conditions matches everyone. Otherwise the
  default value.
- `Evaluation` serializes flat: `{"value": null, "reason": "off"}`,
  `{"value": true, "reason": "rule", "rule_id": 4}` or
  `{"value": false, "reason": "default"}`.
- Conditions compare text. Attributes are top-level keys, a dot included in the name.
  A string is used as is, a boolean as `true` or `false`, and a number as JavaScript's
  `String(value)` prints it, so `10.0` is `10`. A missing key, `null`, an array or an
  object fails every operator, `not_equals` and `not_in` included. `in` and `not_in`
  use every value, and the other operators the first. The four numeric operators need
  both sides to be exactly a JSON number, with no spaces, `+`, `NaN` or `Infinity`.
  `evaluation::number` decides that, and is public since CQR-216, so rule validation
  accepts exactly the numbers evaluation compares.
- The admin reaches `evaluate` from the flag page's "Test attributes" section since
  CQR-219, through `flags::evaluations::store`.
- `tests/fixtures/evaluation-cases.json`: 65 cases with input and expected output, 15
  of them rollouts since CQR-221. Every flag in it has the key `checkout-redesign`.
  The TypeScript SDK runs the same file since CQR-231.

**Implemented (CQR-221),** built 2026-12-06 in the cycle
[`cqr-221-bucket-users-into-rollouts-during-evaluation`](./.cycles/cqr-221-bucket-users-into-rollouts-during-evaluation/plan.md):

- `evaluation::bucket(flag_key, value) -> u32` is public: FNV-1a 32-bit (offset basis
  `2166136261`, prime `16777619`) over the UTF-8 bytes of `"{flag_key}:{value}"`,
  then FNV-1a again over that hash's decimal text, modulo 10,000. Hashing twice spreads
  sequential ids such as `u_1` and `u_2` evenly. The flag key can't change or contain
  `:`, so a user's bucket never moves and is the same in every environment and rule
  of a flag.
- `RuleDefinition::rollout` is an `Option<Rollout>` with `#[serde(default)]`, so a
  rule may leave it out or send `null`. `Rollout` holds `percentage: u32` and
  `hash_attribute`. `definition` reads a negative percentage, which the form won't
  save, as 0.
- A rule serves a user when its conditions all match and, with a rollout, the hash
  attribute's text has a bucket below `percentage * 100`. The text is the one
  conditions compare, so `42` hashes as `"42"` and `true` as `"true"`. A missing or
  `null` hash attribute, an array or an object is never in. A user outside the
  rollout moves on to the next rule, then the default, and `Evaluation` keeps its
  shape: the reason is `rule` with the rule's id.
- Widening a rollout only adds users. Ids `u_1` to `u_10000` at 25% put 25.33% in.
- `tests/fixtures/bucket-cases.json`: 13 `{ key, value, bucket }` cases computed with
  a JavaScript port, including UTF-8, the empty text and three keys. The SDK checks
  its own hash against it since CQR-231.

**Implemented (CQR-229),** built 2026-12-06 in the cycle
[`cqr-229-serve-an-environments-flags-at-the-sdk-endpoint`](./.cycles/cqr-229-serve-an-environments-flags-at-the-sdk-endpoint/plan.md):

- `src/actions/flag_definitions.rs`: `definition(flag, row)` turns a flag and its
  optional `flag_environments` row, rules loaded, into a `FlagDefinition`. It moved
  here from `flags::evaluations`, which still uses it. An off row gives no rules.
  `for_environment(environment)` loads every flag with that environment's row and the
  row's rules in position order, then `id`, in three queries whatever the number of
  flags, and returns a `BTreeMap` by key.
- `evaluation::Payload`: `{ environment, features }`, the environment's key and that
  map, so features serialize sorted by key. Every flag is in it: off or with no row,
  it's `enabled: false` with `rules: []`. CQR-284 took out a missing rollout's
  `"rollout": null` and an off flag's default value.
- `sdk_payloads::show` serves `GET /api/sdk/{client_key}`. An unknown key is a 404. A route
  binding found the connection until CQR-285. No sign-in: the key is public.
  A 200 has `cache-control: public, max-age=30` and an ETag, and a matching
  `If-None-Match` gets a 304. The 404 has neither. `CacheHeaders` did both until the
  handler took over in CQR-283.
- `tests/fixtures/sdk-payload.json`: a `production` payload with four flags, one per
  value type, covering every operator, rules with and without rollouts and an off
  flag. `Payload` round-trips it. The SDK's evaluator reads the same shape (CQR-231),
  and the client's tests serve it as the API's response (CQR-233).

**Implemented (CQR-230),** built 2026-12-06 in the cycle
[`cqr-230-cache-the-sdk-payload-until-a-flag-changes`](./.cycles/cqr-230-cache-the-sdk-payload-until-a-flag-changes/plan.md):

- `sdk_payloads::show` kept the payload in the cache for an hour, under its version, until
  CQR-283 moved it to memory. It looked its connection up on every request until CQR-285.
- Since CQR-277, requests in one process that need the same payload at once share one
  build. A failed one gives them all its error at once, and the next request builds
  again.
- `src/listeners/sdk_payloads.rs`: `version()` reads the counter `sdk:payload:version`, and
  `bump()` adds one. One counter for every environment: a bump rebuilds each payload, on
  its next request until CQR-285 and in the next tick since.
- 12 listeners, written by a `bump_on!` macro, bump on `Created`, `Updated` and
  `Deleted` of `Flag`, `Environment`, `FlagEnvironment` and `TargetingRule`, the last
  two only for a live revision's rows since CQR-245. They run
  after the transaction commits, so the reorder bumps once both moves land.
  `SdkConnection` writes don't bump: connections aren't in the payload.
- `flags::environments::update` called `bump()` itself, since its `upsert` fires no
  model events, until CQR-245 sent it to the draft.

**Implemented (CQR-231),** built 2026-12-06 in the cycle
[`cqr-231-port-evaluate-to-the-typescript-sdk`](./.cycles/cqr-231-port-evaluate-to-the-typescript-sdk/plan.md):

- `sdk/src/evaluate.ts` ports `src/evaluation.rs` function for function: `evaluate`,
  `matches`, `includes`, `text`, `number`, `bucket` and `fnv1a32`. Types mirror the
  payload in snake_case: `Payload`, `FlagDefinition`, `RuleDefinition` (`rollout`
  optional or `null`), `Rollout`, `Condition`, `Operator`, `Evaluation` and
  `Attributes`, whose values are `unknown`.
- Where JavaScript differs, the port matches what Rust receives as JSON: attributes
  are read with `Object.hasOwn`, `NaN`, `Infinity` and `undefined` have no text, and
  `number` rejects a parse that isn't finite, as `serde_json` refuses `1e400`. The
  hash uses `TextEncoder`, `Math.imul` and `>>> 0`.
- `sdk/src/evaluate.test.ts` runs every case of `evaluation-cases.json` and
  `bucket-cases.json`, plus direct checks for own keys, values JSON can't carry and a
  fall-through across two rollouts.
- `sdk/package.json`: private, `type: module`, `exports` to `dist/index.js` and
  `dist/index.d.ts`, `files: ["dist"]`, a `build` script running `tsc`, no
  dependencies. `sdk/tsconfig.json` uses `NodeNext`, `lib` `ES2022` and `DOM`, and
  `types: []`. `/sdk/dist` is git-ignored. Apps install the folder or a packed
  tarball.
- The root `tsconfig.json` includes `sdk/src/**/*.ts`, so `types:check`, `vp check`
  and `vp test` cover the SDK.
- Known gap: numbers JavaScript prints in exponent form (from `1e21`, below `1e-6`)
  print in full in Rust, so such an attribute may compare differently on each side.
  Neither fixture has one.

**Implemented (CQR-233),** built 2026-12-06 in the cycle
[`cqr-233-load-flags-in-the-sdk-client`](./.cycles/cqr-233-load-flags-in-the-sdk-client/plan.md):

- `sdk/src/client.ts`: `createClient({ apiHost, clientKey, fetch? })` returns `load`,
  `refresh`, `evaluate`, `getValue` and `isOn`. `load` and `refresh` are one function:
  `GET {apiHost}/api/sdk/{clientKey}`, trailing slashes trimmed and the key encoded,
  rejecting on a network error or a non-2xx status, and replacing the payload in
  memory only once a response parses. No polling, no retries.
- The `fetch` option, or the global one read at `load`, is called as a plain function,
  since browsers' `fetch` throws when called as a method of another object.
- `evaluate(key, attributes = {})` hands the flag to CQR-231's port, reading
  `features` with `Object.hasOwn`. A missing key, or no payload yet, is
  `{ value: null, reason: "unknown" }`, a reason only the SDK gives (`ClientEvaluation`).
  `getValue` returns its fallback for a `null` value, off or unknown, and `isOn` is
  `getValue(key, attributes, false) === true`.
- `sdk/src/index.ts` exports `createClient` and the `Client`, `ClientEvaluation` and
  `ClientOptions` types with CQR-231's. Since CQR-260, also `subscribe`, `close`, and
  the `EventSourceLike` and `EventSourceConstructor` types, and `refresh` is no longer
  `load`.

**Implemented (CQR-254),** built 2026-12-11 in the cycle
[`cqr-254-evaluate-saved-groups-in-the-sdk`](./.cycles/cqr-254-evaluate-saved-groups-in-the-sdk/plan.md):

- `evaluate(flag, attributes, savedGroups = {})` ports CQR-252's four operators line for
  line. `SavedGroup` is `{ ids: string[] }` or `{ conditions: Condition[] }`, and
  `SavedGroups` a record of them by key; `Payload.saved_groups` is optional. Groups
  are read with `Object.hasOwn`, so a key such as `constructor` names no group.
- An ID group's list becomes a `Set` the first time it's read, kept in a `WeakMap` by
  the list, so a 10,000-ID group isn't scanned on every check. A refresh parses new
  lists, so no set outlives its payload.
- The client passes `payload.saved_groups ?? {}`, so a payload from an older server
  loads and its group rules match no one. `index.ts` exports `SavedGroup` and
  `SavedGroups`. The package is 0.2.0.
- `sdk/src/evaluate.test.ts` runs all 90 cases of `evaluation-cases.json`, the skip
  gone.
- `sdk_connections::show` passes `app_url`, `laravel::config().app.url`, and
  `resources/js/lib/sdk-snippet.ts` builds the page's snippet from it and the key.

**Implemented (CQR-232),** built 2026-12-06 in the cycle
[`cqr-232-evaluate-every-flag-at-post-api-evaluations`](./.cycles/cqr-232-evaluate-every-flag-at-post-api-evaluations/plan.md):

- `src/http/guards.rs`: `ApiKeys`, a `#[singleton]` `RequestGuard` as the framework's
  stateless-auth guide writes one. It reads `Authorization: Bearer` only and looks the
  secret up with `ApiKey::find_by_secret`, so a secret in the query string, a wrong or
  deleted key, or no header authenticates nothing. `ApiKey` implements
  `Authenticatable` with its `id`, no password and no remember token: nothing signs a
  key in to a session.
- `src/routes/api.rs` puts `POST /api/evaluations` behind
  `Authenticate::via::<ApiKeys>()`. The rejection is a 401 with
  `{"message": "Unauthenticated."}`. The `api` group has no session, so an admin's
  session cookie is a 401 there too.
- `src/http/handlers/evaluations.rs`: `store` takes `Authenticated<ApiKey>` and the
  `EvaluateFlags` input, `#[validate(anyone)]` since the guard has already checked the
  key. `attributes` is an optional JSON object: missing or `null` evaluates with `{}`,
  and an array, a string or a number is a JSON 422 on `attributes`. It runs every flag
  of the key's environment through `evaluate` and answers `{ environment, features }`,
  features sorted by key, each an `Evaluation`: `{"value": null, "reason": "off"}` for an
  off flag. One environment per key. No cache headers, and nothing is stored or logged.
  It read the flags from the database until CQR-280.

**Implemented (CQR-244):** `definition` reports a rule's `origin_id` as its id, so
payloads, `POST /api/evaluations` and Test attributes name a rule the same way after
every publish. `describeReason` numbers a rule by matching `rule_id` against
`origin_id`. Until CQR-245 copies rules, every `origin_id` equals its `id`.

**Implemented (CQR-252),** built 2026-12-11 in the cycle
[`cqr-252-evaluate-saved-groups`](./.cycles/cqr-252-evaluate-saved-groups/plan.md):

- `evaluate(flag, attributes, groups: &SavedGroups)`. `SavedGroups` is a `BTreeMap` of
  key to `GroupDefinition`, which serializes externally tagged: `{"ids": [...]}`, a
  `BTreeSet` so a payload lists IDs sorted, or `{"conditions": [...]}`.
- `in_group` and `not_in_group` read the condition's attribute as text, as every
  operator does, and look it up in an ID group. A missing attribute fails both, as it
  fails `not_in`. `matches_group` and `not_matches_group` ignore the condition's
  attribute: every one of a condition group's conditions must match, checked against
  no groups. An unknown group or one of the wrong kind fails all four, `not_` included.
- `tests/fixtures/evaluation-cases.json`: 90 cases, 25 of them group cases with an
  optional `saved_groups`. The SDK's runner skips those until CQR-254.
- `flag_definitions::saved_groups(definitions)` collects the keys the rules name and
  loads them in one query; a key with no group is left out. An off flag has no rules,
  so its groups stay out, as do draft rules', other environments' and, for a scoped
  connection or key, other projects'.
- `Payload` gains `saved_groups`, `#[serde(default)]` so an older payload reads as none.
  The payload, `POST /api/evaluations` and Test attributes, per revision, all pass the
  groups to `evaluate`. `tests/fixtures/sdk-payload.json` adds `beta-banner` with an
  `in_group` and a `matches_group` rule, and both seeded groups.
- `bump_on!` adds `Created`, `Updated` and `Deleted<SavedGroup>`. Created too, since a
  rule may name a key before its group exists.

**Implemented (CQR-259),** built 2026-12-11 in the cycle
[`cqr-259-stream-payload-changes`](./.cycles/cqr-259-stream-payload-changes/plan.md):

- The ETag is `W/"` and the hex of the first 16 bytes of the SHA-256 of the plain JSON, and
  `"`. It's weak, with the `W/`, since CQR-284. A test holds the stream's equal to the payload
  response's.
- `sdk_streams::show` serves `GET /api/sdk/{client_key}/stream` as an
  `EventStream`. Its producer sends a `payload` event,
  `{"etag": "W/\"…\""}`, then subscribes to `PayloadWatch`. On each wake it ends when
  its connection is gone; it reads the current payload's ETag from memory and sends it only
  if it changed, since every environment shares the version; then it ends once an hour
  has passed by `laravel::now()`. ETag before age, so a change that lands with the
  last wake still goes out. `keep_alive(25.seconds())` and `without_end_event()`: a
  plain end, so `EventSource` reconnects. An unknown key is a 404.
- `src/listeners/sdk_payloads.rs`: `PayloadWatch`, a `#[singleton]` around a
  `tokio::sync::watch` sender, one per application, so one per server process. `watch`, the
  `watch-sdk-payloads` tick registered in `src/app.rs` every second for server processes,
  wakes every stream whether or not something changed, so each checks its age and its
  connection once a second. Until CQR-285 it returned at once with no open stream. tokio
  gains its `sync` feature.
- Tests don't run ticks on a timer: `tests/sdk_streams.rs` opens a stream beside a
  script that waits for `PayloadWatch::streams()`, writes, calls
  `app.tick("watch-sdk-payloads")`, and ends the stream by travelling two hours, so the
  test client can read the whole body.

**Implemented (CQR-260),** built 2026-12-11 in the cycle
[`cqr-260-sdk-subscribe-to-changes`](./.cycles/cqr-260-sdk-subscribe-to-changes/plan.md):

- `createClient` takes `streaming` and `EventSource`, an `EventSourceConstructor`:
  `new (url) => EventSourceLike`, the `addEventListener("payload", …)` and `close()` the
  client uses. The browser's constructor fits it, and a test type-checks that. The
  option falls back to `globalThis.EventSource`; with `streaming` and neither, `load()`
  rejects before fetching. The SDK, 0.3.0, keeps no runtime dependencies.
- `update(init, standIn)` fetches and applies a payload: it holds the body's text,
  which decides whether the flags changed, and the response's `etag`, or `standIn`
  when the header can't be read. `load()` sends no init; `refresh()`, now its own
  function, sends `cache: "no-cache"`, so a browser revalidates past the payload's
  30-second `max-age` instead of answering from its cache. Since CQR-285 it also makes the
  server look for a newer payload first.
- After the first `load()` that succeeds, a streaming client opens
  `{apiHost}/api/sdk/{clientKey}/stream`. A `payload` event records its ETag as the
  latest, ignoring data without one, and calls `sync()`: one refresh at a time, until
  the client holds the latest ETag or has just asked for it, with the event's ETag as
  the stand-in. A failed refresh keeps the flags and waits for the next event, which
  `EventSource` sends on reconnect too.
- `subscribe(listener)` adds to a `Set` and returns the unsubscribe. A load, refresh or
  stream refresh whose text changed calls every listener, the first load included.
  `close()` closes the stream, clears the listeners, and stops `sync()`, events and
  later loads from streaming again; checks keep the last flags.
- `src/config/cors.rs` exposes `etag` (`header::ETAG`), since a cross-origin browser
  can't read it otherwise.

**Implemented (CQR-283),** built 2026-12-24 in the cycle
[`cqr-283-stop-using-postgresql-as-the-cache`](./.cycles/cqr-283-stop-using-postgresql-as-the-cache/plan.md):

- `CACHE_STORE=redis`. Redis holds the payload version, the sign-in limit, the cache locks and
  the queue's signals, and since CQR-285 each new payload for a minute. Sessions and the queue
  stay in PostgreSQL.
- `src/actions/payloads.rs`: `Payloads`, a singleton, keeps the newest finished payload of each
  environment and project, its JSON and its ETag. That payload is current when it was built under
  Redis' version, or was started after somebody asked for that version. The second rule stops
  readers with the versions from before and after a publish from replacing each other's builds.
  Every read asked Redis until CQR-285. A stream keeps only the ETag it last sent, so it doesn't
  hold an old payload in memory.
- `sdk_payloads::show` sends that body with its ETag and answers `If-None-Match` itself, whether it
  names the ETag alone, in a list, as weak or as `*`. `CacheHeaders` never compares an ETag the
  handler set, and gave none to a body over 1 MB. Such payloads have one now.
- A missing version starts at the current time in microseconds, not at 0. Otherwise it could come
  back to a number that a payload in memory still has, once Redis has lost its data.
- While Redis is down, a process serves the payloads in its memory and builds a missing one from
  the database. The first call to fail, or to take a second, marks the cache as down and is
  reported once. The `watch-sdk-payloads` tick then asks every second, and bumps the version when
  Redis answers, for the changes saved meanwhile. Nobody can sign in until then.
- Run Redis without snapshots, with `--save ''`. One restored from a snapshot brings an old
  version back, and since CQR-285 maybe the payload stored under it. A process that takes that
  payload serves it until the next change, or for an hour at most.
- `concurrent()` in `src/testing.rs` gives each test a `CACHE_PREFIX` of its own, so the tests never
  flush a developer's Redis. The other tests keep the cache in memory.

**Implemented (CQR-280),** built 2026-12-24 in the cycle
[`cqr-280-keep-evaluations-from-killing-the-app`](./.cycles/cqr-280-keep-evaluations-from-killing-the-app/plan.md):

- `evaluations::store` evaluates from the payload in `Payloads`, which keeps it parsed beside its
  JSON. An evaluation now queries the database once, to find its key. It sees a change when the
  payload does, and while Redis is down it answers from memory too.
- `limit_evaluations`, in `src/http/middleware/evaluation_slots.rs`, lets each process run 100
  evaluations at once. The next one gets a 503 with `Retry-After: 1`. It isn't logged, and it
  doesn't count as one of the key's requests. The middleware runs before the guard, so requests
  that wait for the database to find their key take a slot too.
- With 1,000 flags, one app with 2 CPUs and 1 GiB holds 2,400 to 2,880 evaluations a second, where
  it held 120 to 130. Asked for 5,000 it answers 3,300 and refuses the rest, at 92 MiB.

**Implemented (CQR-284 and CQR-285),** built 2026-12-25 in the cycle
[`cqr-284-compress-the-payload-and-serve-it-from-memory`](./.cycles/cqr-284-compress-the-payload-and-serve-it-from-memory/plan.md):

- A build writes the JSON, hashes it and compresses it with `flate2`, once, on a blocking thread.
  `ServedPayload` keeps both copies. `sdk_payloads::show` sends the gzip one when
  `Accept-Encoding` allows `gzip` or `*`, and the plain one otherwise. Both, and the 304, carry the
  same weak ETag and `Vary: Accept-Encoding`. `If-None-Match` matches with or without the `W/`. The
  load tests' 1,000 flags are 43 KB compressed, where they were 597 KB.
- The JSON leaves out a missing rollout and an off flag's default value. Every SDK since 0.1.0 reads
  that the same way. An on flag whose default is `null` still sends it, since SDKs before 0.3.1
  would give `undefined`.
- The `watch-sdk-payloads` tick runs on every server, from its start and then every second, with or
  without streams. It reads the version from Redis, then asks the database who reads payloads. It
  brings the payload of each environment and project they read up to that version, two at a time,
  and then wakes the streams. A payload that nobody reads any more leaves memory. A publish only
  raises the version, so changes between two ticks share one build.
- `src/actions/readers.rs`: `Readers`, a singleton, keeps the SDK connections by client key, and the
  environments and projects that API keys read. The tick asks for both, in two queries that get a
  second together. When they fail the old list stays, and the outage is reported once. A key that
  isn't in the list costs one query, so a new connection works at once and an unknown key is a 404.
  Deleting a connection or its environment takes the key out at once on that server, and the other
  servers find out in their next tick.
- Payload reads, streams and evaluations use `Payloads::ready`, which takes the payload in memory. So
  a payload read runs no query and no Redis call, and an evaluation runs one query, for its secret
  key. While a new payload is being built, or when that fails, they get the old one. With none in
  memory yet, they wait for the build.
- A payload read with `Cache-Control: no-cache` or `max-age=0` uses `Payloads::current`, which asks
  Redis for the version first. The SDK's refresh sends that, so an app that heard of a change from
  one server gets it from another that hasn't ticked yet.
- The server that builds a payload leaves the gzip copy in Redis for a minute, as base64, under
  `sdk:payload:v2:{version}:{environment}:{project}`, with the `v2` since CQR-286. The others take it
  from there. A copy that can't be read is reported and built again. A release that changes the JSON has to rename that key, in
  `payloads::shared_key`, or its servers could take what the release before it stored.
- A build gives up after 10 seconds in the database. The tick reports the first failure for each
  environment and project, and then none until one succeeds.
- An hour after a payload was finished, the tick gets it again. When the new one differs under the
  same version, nobody announced the change, so the tick raises the version for the other servers.

**Implemented (CQR-286),** built 2026-12-26 in the cycle
[`cqr-286-leave-out-saved-groups-an-app-already-has`](./.cycles/cqr-286-leave-out-saved-groups-an-app-already-has/plan.md):

- The payload has a `groups_version`, a hash of its `saved_groups`. An app sends the one it has, as
  `GET /api/sdk/{client_key}?groups={version}`. While the groups are still at that version it gets the
  payload without `saved_groups`. With any other version, or none, it gets everything, so a change to a
  group brings the flags and the groups in one answer.
- An app keeps its groups when `saved_groups` is missing. A payload that uses no group sends `{}`.
- `ServedPayload` holds both copies, each as plain JSON and as gzip, from one build. `ServedPayload::body`
  picks one. Both have the full payload's ETag, which is the one the stream sends. Redis holds only the
  full copy, and a server that takes it from there writes the other one itself.
- The SDK, 0.4.0, names the version it holds in every read. It puts the groups it held when it asked
  back into an answer without any, and replaces its payload in one assignment, so no check sees new
  flags with old groups. It refuses an answer whose missing groups it doesn't have, which a cache that
  ignores query strings could give, and keeps what it had. To tell whether anything changed it compares
  the flags and `groups_version`, not the body's text, which differs between the two copies.
- SDK 0.3.1 and older send no version and get everything, as before. A server from before CQR-286 names
  no version, so SDK 0.4.0 gets everything from it.
- With 1,000 flags and 10,000 UUIDs in a group, an app downloads 15 KB after a change to a flag
  instead of 225 KB. With a publish every second and 5,000 reads a second, a tenth of them first
  loads, that's 1.43 Gbit/s instead of 8.27. The second copy costs 14 to 30 MiB at peak.

## Quality gates

CI, `.github/workflows/ci.yml`, runs them in a Rust job and a Frontend job on every PR
and on each push to `main`.

| Command               | What it checks                                                                                           |
|-----------------------|----------------------------------------------------------------------------------------------------------|
| `cargo test`          | Tests, 601 today: the flags alone for an app that names the groups version it has, the groups too for any other version and after a change to a group, and empty groups for a payload that uses none in `tests/sdk_payloads.rs` (4 more, CQR-286), the payload compressed for those who take gzip and plain for the others, one weak ETag for both, an off flag without its default and an on flag's default of `null`, a read that needs neither the database nor the cache, a change waiting for the next tick unless the reader refreshes, changes between two ticks sharing one build, a payload outlasting failed builds, a shared one that can't be read, one that nobody reads leaving memory, a known key found in memory and through an outage of the database, a new key before the next tick, an environment's keys stopping with it and a failed flush leaving every count to the next in `tests/sdk_payloads.rs` (12 more, CQR-284 and CQR-285), the old payload while the new one is built, a refresh on an instance that hasn't ticked, a deleted key on every instance and one deleted during a tick, known keys while the database doesn't answer, an instance taking the payload another one built, changes at once ending on the newest payload everywhere and a change nobody announced in `tests/concurrency.rs` (8 more, CQR-285), an evaluation that builds nothing and leaves the cache alone in `tests/api_evaluations.rs` (1 more, CQR-285), a stream through an outage of the database and past a failed build in `tests/sdk_streams.rs` (2 more, CQR-285), an evaluation from the payload in memory and the 503 past the limit in `tests/api_evaluations.rs` (2 more, CQR-280), weak and listed ETags, a payload over a megabyte, the hour in memory, a lost version, reads and changes while Redis is down or was never there, an outage reported once and an old version taking the newer payload in `tests/sdk_payloads.rs` (8 more, CQR-283), a stream through a Redis outage and one letting go of a rebuilt payload in `tests/sdk_streams.rs` (2 more, CQR-283), drafts, publishing, sign-in, invitations, roles, new keys and SDK reads under simultaneous requests in `tests/concurrency.rs` (20, stress tests cycle, and 6 more, CQR-273 to CQR-283), the dashboard's default environment, cards, Elsewhere groups and `?differs` pages, open drafts reaching the environment, readers, webhooks for admins only with each status, the hourly line, streams open, each health and each reader's requests and last use in `tests/dashboard.rs` (22 more, dashboard cycle), requests and 304s counted per hour, `last_used_at` never moving back, an unknown key and the prune in `tests/sdk_payloads.rs` (4 more, dashboard cycle), an evaluation counted against its key and a rejected key counting nothing in `tests/api_evaluations.rs` (2 more, dashboard cycle), open streams rising and falling, two processes adding up beside a stale row, and their prune in `tests/sdk_streams.rs` (3 more, dashboard cycle), the Standard Webhooks example signature, new secrets decoding as keys, deliveries kept until their webhook is deleted, a delivery's signed request and recorded attempt, the retry schedule then the failure, no response recorded and retried, an attempt signing with the secret it has then, a disabled webhook getting only pings, a publish queuing one event per reached environment to the webhooks hearing it there, group changes reaching every webhook hearing them without their IDs, Send test for admins only, and the page's newest 20 deliveries in `tests/webhook_deliveries.rs` (12, CQR-262), the webhook factory, new secrets differing, events by name with no secret in the JSON, the encrypted column, the environment cascade, guests sent to sign in from every `/webhooks` route, editors and viewers refused every one, the list by name, the forms' environments and events, creating with a new secret and its audit event, an unticked switch, bad input, the page's secret, updating with the changes recorded, saving without changes, rotating and deleting in `tests/webhooks.rs` (18, CQR-261), `manage_webhooks` per role in `tests/roles.rs` (CQR-261), a webhook's events linking to its page for admins only in `tests/audit_log.rs` (1 more, CQR-261), `access-control-expose-headers: etag` on a cross-origin payload request in `tests/sdk_payloads.rs` (1 more, CQR-260), the stream's first ETag against the payload's `etag` header, an unknown key, the hour limit, a deleted connection, a change in the stream's environment, in another one and in another project, ticks without a change, the 59-minute mark, and no keep-alive at 20 seconds but one at 26 in `tests/sdk_streams.rs` (11, CQR-259), the connection page's `stream_endpoint` in `tests/sdk_connections.rs` (1 more, CQR-259), a number and a boolean sent as JSON evaluating like their text in `tests/evaluations.rs` (1 more, CQR-258), any attribute saving without a schema, undeclared and archived attributes refused with one, operators and values that don't fit a type, the hash attribute as an identifier, and both rule forms' `attributes` in `tests/targeting_rules.rs` (6 more, CQR-257), an ID group's attribute as an identifier, a condition group's conditions under the schema, and both group forms' `attributes` in `tests/saved_groups.rs` (3 more, CQR-257), the flag page's `attributes` in `tests/flags.rs` (1 more, CQR-257), each type's operators and values and the schema without archived attributes in `tests/attributes.rs` (1 more, CQR-257), guests sent to sign in from every `/attributes` route, the list by key with uses, creating an enum with its values trimmed and in order, values ignored for other types, bad keys, types and values, a dotted key in every route, viewers' 403s beside an editor's writes, the edit page for every role, updating with the key and type fixed and the changes recorded, archiving and unarchiving, and the refused then allowed delete in `tests/attributes.rs` (11 more, CQR-256), the uses count over live and draft rules, rollouts and both group kinds there (1 more, CQR-256), the refusal's phrase in the handler's unit test (1, CQR-256, no database), an attribute's events linking to its page in `tests/audit_log.rs` (1 more, CQR-256), `manage_attributes` per role in `tests/roles.rs` (CQR-256), the attribute factory, unique keys, a dotted key, every data type saving, loading and serializing, an enum's values in order, the identifier and archived flags, and the seeder's five attributes in `tests/attributes.rs` (7, CQR-255), each group operator saving with a group of its kind and the `matches` ones saving no attribute, an unknown group, the wrong kind, no group and a missing `in_group` attribute as field errors, both rule forms listing every group by name, the flag page's `saved_groups` from its live and draft rules, and Test attributes on the draft agreeing with a group rule added by the form in `tests/targeting_rules.rs` (5 more, CQR-253), the four group operators taking one value in `tests/targeting_rules.rs` (1 more, CQR-252), a group's conditions refusing them in `tests/saved_groups.rs` (1 more, CQR-252), a payload carrying only its live rules' groups, a scoped payload only its project's, a group's new IDs changing the next payload, and creating and deleting a group bumping the version in `tests/sdk_payloads.rs` (4 more, CQR-252), the API answering a group rule as the payload does in `tests/api_evaluations.rs` (1 more, CQR-252), a draft's group rule in Test attributes in `tests/evaluations.rs` (1 more, CQR-252), the 25 group cases joining `evaluation-cases.json` (CQR-252), guests sent to sign in from every `/saved-groups` route, the list by name with sizes and no members, creating an ID group from pasted text and a condition group, bad keys, names, kinds, attributes, empty lists, 10,001 IDs and bad conditions, viewers' 403s beside an editor's writes, the edit page for every role, updating with the key and kind fixed and the IDs recorded as counts, a condition group's validation on edit, Used by over live, draft, discarded and look-alike rules, and the refused then allowed delete in `tests/saved_groups.rs` (11 more, CQR-251), the ID split and thousands separators in the handler's unit tests (2, CQR-251, no database), a group's events linking to its page in `tests/audit_log.rs` (1 more, CQR-251), `manage_saved_groups` per role in `tests/roles.rs` (CQR-251), the saved group factory, unique keys, an ID group and a condition group saving, loading and serializing with their kind, and the seeder's two groups in `tests/saved_groups.rs` (5, CQR-250), every role reading the log and a guest sent to sign in, 50 a page newest first, the user, subject and flag filters with a deleted flag still found and kept in the page links, links only for existing subjects and `/users` only for admins, and the flag page's last five events in `tests/audit_log.rs` (5 more, CQR-249), every recorded action, a denied or failed write recording nothing, a removed user's events keeping their name, and no secret, token or password in any details in `tests/audit_log.rs` (9, CQR-248), the one-line summary in `tests/revision_diff.rs` (3 more, CQR-247, no database), the history newest first, a past revision against its base, restoring a draft equal to the old revision and publishing it back, Restore's 409, 404s and 403, and the review page's `restorable` in `tests/flag_revisions.rs` (5 more, CQR-247), the header every tab shares, `?view=live` and a review with no draft in `tests/flag_revisions.rs` (3 more, CQR-266), the Test tab returning to the revision it evaluated in `tests/evaluations.rs` (1 more, CQR-266), the default value's own route in `tests/flags.rs` (2 more, CQR-268), the saved groups, the reach and the live revision's publisher on the review in `tests/flag_revisions.rs` (2 more, CQR-270), a published rollout's webhook body in `tests/webhook_deliveries.rs` (1 more, CQR-270), what a draft reaches in `tests/revision_diff.rs` (3 more, CQR-246, no database), publishing live with one bump, an admin alone publishing a draft that reaches a protected environment by a rule or by the default value, the 422, 404s and 403 around it, the next draft after a publish, and the review page's changes and `blocked_by` in `tests/flag_revisions.rs` (7 more, CQR-246), the comparison of two revisions in `tests/revision_diff.rs` (8, CQR-245, no database), the first change opening a draft copy, later changes sharing it, stale rule ids reaching the copies, a rule deleted in the draft as a 404, a failed write opening nothing, labels at once and a new default value in the draft, discard and the next draft, only an open draft discarded and not by a viewer, the page's `draft` and `changes`, and Test attributes per revision in `tests/flag_revisions.rs` (10 more, CQR-245), an editor drafting in a protected environment in `tests/roles.rs` (CQR-245), a form-made flag's published revision 1 with its people, a factory flag's, rows and rules joining the live revision, numbers unique per flag, one draft per flag, a new rule its own origin and a copy keeping its own, deleting a flag removing its revisions, a draft changing no payload, API answer, flag page, list badge or Test attributes, and rules going out under their origin ids in `tests/flag_revisions.rs` (10, CQR-244), the seeded development payload as served before revisions in `tests/sdk_payloads.rs` (1 more, CQR-244), a scoped connection's payload holding only its project's flags, cached apart from an unscoped one, and a flag moved out and back in `tests/sdk_payloads.rs` (2 more, CQR-243), the connection form's projects, saving with a project or for all, an unknown project, an update ignoring the project, and the project on the list, page and edit form in `tests/sdk_connections.rs` (5 more, CQR-243), `issue` keeping the project, the key form's projects, saving with a project or for all and an unknown project in `tests/api_keys.rs` (4 more, CQR-243), a scoped key evaluating only its project's flags in `tests/api_evaluations.rs` (1 more, CQR-243), a project used by connections or keys refusing its delete with every use named, and the edit form's three counts in `tests/projects.rs` (2 more, CQR-243), the forms' projects by name, saving with a project or none, moving a flag between projects and out, an unknown project as a field error, the flag page's project, the list filtered for all, one project and none, an unknown key listing nothing, and page 2 keeping the filter in `tests/flags.rs` (8 more, CQR-242), the list's search, its Drafts tab and the three filters together in `tests/flags.rs` (3 more, CQR-265), guests sent to sign in from every `/projects` route, the list by name with flag counts, creating, bad keys and names, the edit form's count, renaming with the key fixed, deleting, the refused delete's message, editors and viewers getting 403 from both forms and every write, and unknown keys in `tests/projects.rs` (14 more, CQR-241), `manage_projects` per role in `tests/roles.rs` (CQR-241), the project factory, unique keys, a flag with no project, both relationships, unloaded relationships out of the JSON, a project with flags refusing its delete, the seeder's `checkout` and the `flags` seeder alone in `tests/projects.rs` (8, CQR-240), a valid link's form, accepting creating the user, signing them in and their new password working, a signed-in user sent to the dashboard, `/invitations/create` still needing an admin, a used link and expired, revoked and unknown links answering the 404 message on the page and the form, and bad input creating nothing in `tests/invitations.rs` (7, CQR-239), issuing keeps only the token's hash, a token per invitation, `find_pending` skipping other, expired and accepted ones, the factory's states, removing the inviter, unique hashes, non-admins refused the form, the store and the delete, the form, the link flashed once and lowercased, a user's and a pending invitation's email as field errors, bad input, `/users` listing pending invitations without their hash, and revoking in `tests/invitations.rs` (14, CQR-238), guests, viewers and editors kept from `/users` and its writes, the list by name without passwords, a role change reaching the user's next page through a real session, an unknown role, changing your own role, removing yourself, `is_last_admin`, removing a user, and a removed user signed out with Remember me in `tests/users.rs` (9, CQR-237), an editor's writes in an unprotected environment beside a protected one and an admin's in a protected one in `tests/roles.rs` (2 left of 4, CQR-236, landing in the draft since CQR-245), the seeder protecting production only, a new environment unprotected, an admin creating a protected one and protecting and unprotecting one, the edit form's `protected`, and an editor refused protecting one in `tests/environments.rs` (6, CQR-236), every write and form page refused to a viewer with nothing changed, a viewer still reading every page and testing attributes, an editor's flag and connection writes and form pages, an editor's rollout change, an editor refused on environments and keys, an admin's environment and key writes, and `auth.can` per role and for a guest in `tests/roles.rs` (9, CQR-235), a role-less user is a viewer, the factory's roles, every role saving and loading, an unknown role failing to load, `can_edit` and `is_admin`, the shared role and the seeded users in `tests/users.rs` (7, CQR-234), sign in, sign out, the throttle and the shared user in `tests/auth.rs` (18, CQR-201), the dashboard, the `/` redirects and history encryption in `tests/dashboard.rs` (7, CQR-200), the flag factory, unique keys and `ValueType::parse` (3, CQR-203), the flags list (5, CQR-204), the flag page (4, CQR-205), creating flags (8, CQR-206) and editing and deleting them (8, CQR-207) and the list's rule counts per environment (1, CQR-212 and CQR-265) in `tests/flags.rs`, the environment factory, unique keys and the seeder's order (3, CQR-208) and listing and creating environments (7, CQR-209) and editing and deleting them (8, CQR-210) in `tests/environments.rs`, the per-environment state, its cascades, the seeder and the toggle in `tests/flag_environments.rs` (13, CQR-211), the targeting rules table, its cascades and serialization in `tests/targeting_rules.rs` (7, CQR-213), the rollout columns' defaults, the `rollout` state and their serialization (5, CQR-220), the flag page's rules and the seeded rules there (4, CQR-215) and adding a rule, its validation and where it lands (13, CQR-216) and editing and deleting one, and the 404 for another flag's or environment's rule (7, CQR-217) and moving one up and down, at the ends, past a gap and across environments (8, CQR-218) and saving a rollout from the form, at 0% and 100%, without one, on edit and turned off, its validation and the edit form's props (8, CQR-222) and changing a percentage alone, widening it over 1,000 ids through `evaluate`, its validation, the 404s for another flag's or environment's rule and for a rule without a rollout, and guests (6, CQR-223), every case of `tests/fixtures/evaluation-cases.json` in `tests/evaluation.rs` (1, CQR-214, no database) and every case of `tests/fixtures/bucket-cases.json`, a quarter rollout's share and widening one (3, CQR-221, no database), testing attributes over HTTP, each reason, the seeded rule, the errors and old input in `tests/evaluations.rs` (8, CQR-219) and a rollout rule and its own hash attribute there (2, CQR-221), the SDK connection factory, the generated client keys, their uniqueness, an environment's connections and the cascade in `tests/sdk_connections.rs` (7, CQR-224) and listing and creating connections, a key sent with the form, their validation, guests and the seeder (9, CQR-225) and the connection page, renaming, an update that ignores the environment and key, deleting, unknown ids and guests (8, CQR-226) and the page's endpoint (1, CQR-229) and app URL (1, CQR-233), the SDK payload fixture's round trip (1, no database), every flag sorted by key, rules in position order, off and missing rows, other environments' rules, an unknown key, the cache headers and 304, and the seeded payload through `evaluate` in `tests/sdk_payloads.rs` (8, CQR-229) and a cached second request, a deleted connection's key, toggling, flag, rule, move, rollout and environment writes, and connections leaving the version alone there (10, CQR-230; the toggle, move and rollout through the page wait in the draft since CQR-245), the secret and its stored hash and prefix, distinct secrets, finding a key by its secret and nothing by other text or after a delete, the factory, unique hashes, the JSON without the hash and the cascade in `tests/api_keys.rs` (9, CQR-227) and guests, the list newest first without secrets, the empty list, the form's environments, the secret flashed once, bad input, deleting a key and an unknown id there (8, CQR-228) and the list's app URL (1, CQR-232), the seeded flags as the ticket shows them, every environment against the flag page, a rule, an off flag and the default, a user outside a 0% rollout, a staging key seeing only staging, the JSON 401s, `attributes` that aren't an object, a body without them and an admin's session in `tests/api_evaluations.rs` (9, CQR-232), and `/api/version`. The rest need PostgreSQL on port 5432: locally the `postgres` container in the Podman machine `podman-machine-default`. `tests/concurrency.rs` also needs Redis on port 6379 since CQR-283: `podman run -d --name redis -p 127.0.0.1:6379:6379 docker.io/library/redis:8-alpine` |
| `cargo clippy --all-targets` | Rust lint                                                                                        |
| `cargo fmt`           | Rust format                                                                                              |
| `npm run types:check` | `tsc --noEmit` over `resources/js/**` and `sdk/src/**`, strict                                           |
| `npm run check`       | `vp check`. Lint with `denyWarnings`, `typeAware` and `typeCheck`. Format with 4-space indent, single quotes, print width 120. Markdown and `resources/views/` are not formatted |
| `npm run build`       | Production frontend build                                                                                |
| `npm test`            | `vp test`, the Vitest 5.1 bundled with Vite+, run once over `resources/js/**/*.test.ts` and `sdk/src/**/*.test.ts`. Unit tests only, no DOM. Today: the 15-row `isAppHref` table (CQR-198), the 9-row `defaultValueText` table (CQR-207), the 5-row `enabledEnvironmentIds` table (CQR-212), the 9-row `describeCondition` table (CQR-215) the 7-row `valuesFromText` and 4-row `valuesText` tables (CQR-216) and the `describeReason` table (CQR-219, 6 rows since CQR-244) and the 3-row `describeRollout` table (CQR-222), and the SDK's 92 evaluation cases (25 of them group cases since CQR-254, and 2 without or with a `null` default since CQR-284), 13 bucket cases and 8 direct checks in `sdk/src/evaluate.test.ts` (CQR-231), and the 3-row `sdkSnippet` test and the client's 10 tests in `sdk/src/client.test.ts` (CQR-233), and the 3-row `evaluationCurl` test (CQR-232), and the 10 rows of `revision-changes.test.ts` (CQR-246), and the 32 rows of `audit-events.test.ts`, one per action plus the flag page's short forms and an unknown action (CQR-249, 35 since CQR-251), and the 12 rows of `saved-groups.test.ts` (CQR-251), and the 5-row `groupKindOf` table and 8 `describeCondition` rows with groups (CQR-253), and the SDK's 3 prototype-key checks and the client's 2 group tests (CQR-254), and the 7-row `describeUse` table and 5 attribute sentences in `audit-events.test.ts` (CQR-256), and the 6-row `operatorsFor` table and 9-row `strayAttributes` table (CQR-257), and 15 `attributesFromFields` and 15 `fieldsFromAttributes` rows in `test-attributes.test.ts` (CQR-258), and the client's 15 streaming tests with a fake server and a fake `EventSource` and the snippet's streaming row (CQR-260), and 4 webhook sentences in `audit-events.test.ts`, its unknown-action row now `experiment.created` (CQR-261), and the 8 navigation tests (CQR-263), and 2 `pageHref` tests, 6 `flagsHref` tests and the 6-row `activeRules` table in place of `enabledEnvironmentIds`'s 5 rows (CQR-265), and the `flagTabs` and `revisionPage` tests, 13 in all (CQR-266), and `describeCondition` with a limit, `ruleTitle`, `percentageOf` and `ruleMark`, 27 in all (CQR-267), and the rows of `revision-changes.test.ts` for `describeRule`, `rolloutNote`, `keyList` and `reachText` (25 more, CQR-270), and the dashboard's `dashboardHref`, `stateText`, `elsewhereText`, `ago`, `draftsText`, webhook, `compact`, `healthLabel`, `silent` and `trafficText` rows and the chart's `hourLabel`, `busiestHour`, `chartSummary`, `scaleTop`, `axisTicks` and `linePath` tests (76 more, dashboard cycle), and what a client does with its saved groups after a change to a flag, a change to a group, a failed read, two reads at once, an older server and flags whose groups it doesn't have (6 more, CQR-286), 503 in all. A `.claude/worktrees/` copy of the repo on disk adds its own tests to the run, so the local count can read higher |

The load tests aren't a gate and CI doesn't run them. `node tests/load/run.mjs` takes about 15
minutes in Podman for each `--size`, and [`tests/load/README.md`](../tests/load/README.md) says
how to read it (stress tests cycle).

## Known technical gaps

- With 1,000 flags, one app with 2 CPUs and 1 GiB holds 12,800 payload reads or 3,200 evaluations a
  second. At 20,000 reads it still answered every read it got, with a p95 of 7 ms, but the load
  generator didn't send all of them. With 5,000 streams open, the last app hears of a publish within
  a second. Measured on 2026-12-25 in CQR-285, which has the numbers from before too.
- A change waits for the next tick, up to a second, and then for its build. That includes a flag
  turned off in an emergency. A tick builds every environment and project that somebody reads, two at
  a time, so with dozens of them it would take longer (CQR-285).
- A server that starts while PostgreSQL is down has no client keys and no payloads, so it can't answer
  until the database is back (CQR-285).
- A server that loses Redis while the others keep it answers a refresh from memory. An app that heard
  of a change from another server then keeps its old flags until the next change, or until its stream
  reconnects within the hour (CQR-285).
- The SDK keeps saved groups only in memory. A page that reloads after any change downloads them
  again, 210 of the payload's 225 KB with 10,000 UUIDs in a group (CQR-286).
- Anyone with a client key can read every ID in the groups that live rules use. Hiding them from
  browsers would mean checking those rules on the server. Nobody has decided that yet (CQR-286).
- Ten deliveries that get no answer keep the worker busy for up to 10 seconds, and the other
  webhooks wait that long (CQR-282).
- Every checkout of this repo shares one Cargo build folder, set in `.cargo/config.toml`. After a
  build in one worktree, `cargo test` in another can run the first one's tests, because Cargo only
  checks that its build is newer than the sources. Run `cargo clean --workspace` before testing
  another checkout (CQR-281).
- The development machine runs Node 22.14.0, below the `^22.18.0` that `package.json`
  and `vite-plus` require. npm warns on install. `vp check` and `vp build` still pass.
- No way to create the first admin in production. Invitations need an admin to issue
  them (CQR-239), and the `database` seeder's `test@example.com`, password `password`,
  is for local development only (CQR-201, decision 1).
- History encryption needs Web Crypto, which browsers offer on HTTPS and `localhost`
  only. A plain-HTTP deployment on another host would break page loads (CQR-200).
- An unknown URL shows the starter's `Error` page, which is light only, with no way
  back but the browser's Back (CQR-200, decision 2). No sidebar item leads there any
  more: Flags works since CQR-204, Environments since CQR-209, SDK connections since
  CQR-225 and API keys since CQR-228. A dead invitation link shows it too, with its
  message (CQR-239).
- The clipboard needs HTTPS or `localhost`, like history encryption. Elsewhere, and in
  the desktop app's browser pane, which denies it, Copy reads "Couldn't copy" and the
  key has to be selected by hand (CQR-225, as-built note 1).
- Browser Back restores an Inertia page from history without asking the server. After
  turning a flag on from its page, Back to `/flags` shows the old badges until the
  next visit. The breadcrumbs and the sidebar make fresh visits (CQR-212, as-built
  note 2).
- The local `.env` keeps sessions and the cache in memory, unlike `.env.example`, so a
  restart signs out anyone without a remember cookie and resets the sign-in throttle.
- Protection covers an environment's switch, rules, order and rollouts only. An editor
  can still edit a flag's default value, which a protected environment serves when no
  rule matches, or delete the flag, which takes its state there with it (CQR-236,
  known gap). Since CQR-245 an editor's changes in a protected environment wait in the
  draft, and only admins publish a draft that reaches them, by a rule, a switch or a new
  default value served there (CQR-246). Deleting a flag stays an editor's.
- `create!(Flag { .. })` returns the flag as inserted, with `published_revision_id`
  still `None`: the listener points the row at revision 1, not the model. Code that
  needs the live revision right after creating a flag reloads it. A flag inserted
  quietly, with events muted, gets no revision at all, and `live_revision_id()` says so
  (CQR-244).
- A discarded draft is compared with the revision published before it, not with the one
  live when it was opened, which is the same unless a restore came between (CQR-247).
- The Vite dev server's Tailwind can miss classes in a file created while it runs,
  until the file is saved again. The production build scans everything (CQR-246).
- `POST /api/evaluations` has no rate limit per key, out of scope for feature 6 (CQR-232).
  A process refuses what goes past 100 at once (CQR-280), whichever key it's for, so one busy
  key can keep the others out. Keys and connections have a `last_used_at` since the dashboard
  cycle, and the dashboard marks a reader with no request in 7 days.
- While Redis is down nobody can sign in, since attempts can't be counted. A change saved
  meanwhile reaches apps when Redis is back, or within the hour if the process that saved it has
  stopped (CQR-283).
- A server crash loses up to 10 seconds of request counts, which wait in memory for the
  `flush-reader-usage` tick (dashboard cycle).
- Writes that fire no model events don't reach apps until the next write through the
  app or the hour's end: seeders run `without_events`, and so do changes made with
  SQL (CQR-230, as-built note 3).
- Tailwind's automatic source detection scans `.specs/`, so class names mentioned in the
  docs end up in `app.css`. Today that's one unused `.font-serif` rule.
  `@source not '../../.specs';` in `app.css` would stop it.
