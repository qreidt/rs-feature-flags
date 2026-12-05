# Plan: Test attributes on the flag page

CQR-219. Planned 2026-12-05. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small to medium, about 3 hours. `evaluate` exists since CQR-214. The new parts
are building its input from loaded rows, and flash data, which the app hasn't used yet.

## What changes

| Area      | Today                         | After this cycle                                                |
|-----------|-------------------------------|-----------------------------------------------------------------|
| Handlers  | No evaluation over HTTP       | `flags::evaluations::store`                                     |
| Routes    | -                             | `POST /flags/{flag}/evaluations`                                |
| Flash     | Not used                      | `evaluations`, typed through `InertiaConfig.flashDataType`      |
| Flag page | Environments and their rules  | Plus a "Test attributes" section with the results               |

## Approach

### 1. Route and input

```rust
route.post("/flags/{flag}/evaluations", flags::evaluations::store);
```

`src/http/handlers/flags/evaluations.rs`, declared with `pub mod evaluations;` in
`flags.rs`.

```rust
#[laravel::input]
#[validate(authenticated)]
pub struct EvaluateFlag {
    #[validate(bail, required, max_length(10_000), JsonObject)]
    pub attributes: Option<String>,
}
```

- `JsonObject`, a `ValidationRule` in the same file: the text parses as a JSON object,
  else "Enter a JSON object, such as {"country": "BR"}." An array, a string or a number
  is valid JSON but not attributes, so the framework's `json` rule isn't enough.
- An `Option` with `required`, so a blank textarea, `null` after
  `ConvertEmptyStringsToNull`, gets "The attributes field is required." rather than a
  decoding error. `{}` is fine: it shows what a user with no attributes gets.
- 10,000 characters is far more than any user's attributes, and keeps the parse cheap.

### 2. The handler

`store(mut flag, Valid(input))`:

1. Parses the attributes into a `Map<String, Value>`. Validation already did, so the
   `invalid!` fallback only guards a mismatch.
2. Loads the flag's rows with their rules by `position`, then `id`, as `flags::show`
   does, and every environment by `id`.
3. For each environment, builds a `FlagDefinition`: `enabled` from its row, `false`
   with no row, the flag's default value, and the row's rules as `RuleDefinition`s.
   Then `evaluate`.
4. Flashes `evaluations`, a list in environment order of
   `{ environment_id, value, reason, rule_id? }`: an `EnvironmentEvaluation` holding
   the id and the `Evaluation` flattened, so each entry has the shape CQR-214 defined.
5. Redirects to `flags::show`.

Nothing is written: no `first_or_create` here, unlike adding a rule. The attributes
travel in the `POST` body, so they stay out of the URL, and the app logs no request
bodies.

### 3. Types

`resources/js/types/index.ts`:

```ts
export type Reason = 'off' | 'rule' | 'default';
export type Evaluation = { environment_id: number; value: unknown; reason: Reason; rule_id?: number };
```

and `flashDataType: { evaluations?: Evaluation[] }` in the `InertiaConfig` declaration,
so `usePage().flash.evaluations` is typed.

### 4. The section

After Environments on `Flags/Show`, a "Test attributes" section:

- A line: "Type a user's attributes as a JSON object to see what each environment
  serves them, and why. Nothing is saved."
- An Inertia `<Form>` posting to `/flags/{key}/evaluations` with
  `options={{ preserveScroll: true, preserveState: true }}`. The textarea is
  uncontrolled, so with the page's state kept it still holds what was typed. Its
  placeholder is `{"country": "BR", "plan": "pro"}`. Errors show under it.
- An "Evaluate" button.
- When `flash.evaluations` is there, a Catalyst table: Environment (the key), Serves
  (the value as code, or "No value" when off) and Why: "Off", "Rule N" or "Default
  value". N is the rule's place among the row's rules on the page, the number the
  list above shows, found by `rule_id`.

### 5. Tests

`tests/evaluations.rs`:

| Test                                         | Checks                                                       |
|----------------------------------------------|--------------------------------------------------------------|
| One result per environment                   | Rule match in an on row, default in an on row with no match, off where there's no row: the flashed list in environment order after following the redirect to `Flags/Show` |
| Off wins over a matching rule                | An off row whose rule matches: `off`, no value              |
| The seeded rule                              | `database` seeder: `{"country": "BR"}` gets `true` by rule in `development`; `{"country": "US"}` gets `false` by default |
| Text that isn't a JSON object                | Blank, `nope`, `[1]`, `"BR"`, `{` and 10,001 characters: invalid on `attributes`, with the messages |
| Nothing is written                           | Row and rule counts, and `updated_at`s, unchanged after an evaluation where an environment has no row |
| Guests are sent to sign in                   | `/login`                                                     |
| An unknown flag is not found                 | 404                                                          |

## Risks

- **Flash across the redirect in tests.** The docs say `follow_redirects` carries the
  session, so `assert_inertia().flash(...)` should see the list. If not, the test reads
  the session after the `POST` instead.
- **`preserveState` and the textarea.** If the page still remounts after the redirect,
  the textarea becomes controlled, its text in state.

## As-built notes

1. **Attributes aren't kept as old input.** When a form fails validation, the framework
   flashes the submitted fields to the session as old input, so a rejected
   `{"email": "ana@example.com"` sat in the session. The ticket keeps attributes out of
   the URL and the logs for that reason, so `src/app.rs` now calls
   `errors.dont_flash(["attributes"])` in `with_errors`, and
   `rejected_attributes_are_not_kept_as_old_input` covers it: it failed before the
   setting. The textarea keeps the text in the browser anyway. The framework's request
   log lines carry the method and route, never the body.
