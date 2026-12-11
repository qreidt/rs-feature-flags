# Plan: Port saved groups to the TypeScript SDK

CQR-254. Planned 2026-12-11. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small, about 3 hours. CQR-252 wrote the server side and the fixtures; this
cycle ports the four operators and stops skipping their cases.

## What changes

| Area                     | Today                                        | After this cycle                                    |
|--------------------------|----------------------------------------------|-----------------------------------------------------|
| `evaluate`               | `(flag, attributes)`, nine operators         | `(flag, attributes, savedGroups = {})`, thirteen    |
| `Payload`                | `environment`, `features`                    | And optional `saved_groups`                         |
| Client                   | Evaluates with no groups                     | Passes the payload's `saved_groups`, or none        |
| `evaluate.test.ts`       | Skips the 25 group cases                     | Runs all 90                                         |
| Package                  | 0.1.0                                        | 0.2.0                                               |

## Approach

`sdk/src/evaluate.ts`, a line-for-line port of `src/evaluation.rs` as before:

- `Operator` gains `in_group`, `not_in_group`, `matches_group` and `not_matches_group`.
- `SavedGroup = { ids: string[] } | { conditions: Condition[] }`, the payload's
  externally tagged shape, and `SavedGroups = Record<string, SavedGroup>`. `Payload`
  gains `saved_groups?: SavedGroups`.
- `matches(condition, attributes, groups)`:
  - The `matches` operators come first, without reading the attribute: every one of a
    condition group's conditions, checked against no groups.
  - `in_group` and `not_in_group` need the attribute's text and an ID group.
  - A key the groups don't own, checked with `Object.hasOwn` so `constructor` isn't a
    group, or a group of the wrong kind, fails all four.
- An ID group's list becomes a `Set` once, kept in a `WeakMap` by the list, so 10,000
  IDs aren't scanned on every evaluation.
- `index.ts` exports `SavedGroup` and `SavedGroups`.

`sdk/src/client.ts` passes `payload.saved_groups ?? {}`.

`sdk/package.json` and the architecture table move to 0.2.0.

## Tests

| File                  | Test                                                                     |
|-----------------------|--------------------------------------------------------------------------|
| `evaluate.test.ts`    | Every fixture case, with its `saved_groups`; the skip goes               |
| `evaluate.test.ts`    | A prototype key such as `constructor` isn't a group                      |
| `client.test.ts`      | The port check passes the payload's groups                               |
| `client.test.ts`      | `beta-banner` from `sdk-payload.json`: `u_3` and staff email in, others out |
| `client.test.ts`      | A payload without `saved_groups` loads, and its group rules fail         |

## Risks

- **A group's `ids` sharing a list across payloads.** The `WeakMap` is keyed by the
  list, and every load parses a new payload, so a refresh never reads an old set.
