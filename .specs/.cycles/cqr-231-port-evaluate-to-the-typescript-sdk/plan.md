# Plan: Port evaluate to the TypeScript SDK

CQR-231. Planned 2026-12-06. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 3 hours. One file of logic, ported from `src/evaluation.rs`,
checked against the two fixtures the Rust tests already run, and the package around it.

## What changes

| Area       | Today                                              | After this cycle                                                  |
|------------|----------------------------------------------------|-------------------------------------------------------------------|
| Evaluation | Rust only, `src/evaluation.rs`                     | Plus `sdk/src/evaluate.ts`, the same rules in TypeScript           |
| Fixtures   | Read by `cargo test`                               | Read by `cargo test` and `npm test`                               |
| Package    | None                                               | `sdk/`, `@rs-feature-flags/sdk`, ESM, no runtime dependencies     |
| Root tools | `tsconfig.json` covers `resources/js/**`           | Plus `sdk/**/*.ts`; `.gitignore` adds `/sdk/dist`                 |

## Approach

### 1. Types

`sdk/src/evaluate.ts` starts with the types, snake_case as the JSON is:

```ts
export type Json = null | boolean | number | string | Json[] | { [key: string]: Json };
export type Operator = 'equals' | 'not_equals' | 'in' | 'not_in' | 'contains'
    | 'greater_than' | 'greater_than_or_equal' | 'less_than' | 'less_than_or_equal';
export type Condition = { attribute: string; operator: Operator; values: string[] };
export type Rollout = { percentage: number; hash_attribute: string };
export type RuleDefinition = { id: number; conditions: Condition[]; rollout?: Rollout | null; value: Json };
export type FlagDefinition = { key: string; enabled: boolean; default_value: Json; rules: RuleDefinition[] };
export type Payload = { environment: string; features: Record<string, FlagDefinition> };
export type Attributes = Record<string, unknown>;
export type Evaluation =
    | { value: null; reason: 'off' }
    | { value: Json; reason: 'rule'; rule_id: number }
    | { value: Json; reason: 'default' };
```

`rollout` is optional and nullable, as Rust's `#[serde(default)] Option<Rollout>`
accepts both. `Attributes` takes `unknown` values: apps pass whatever they have, and
`text` decides what compares.

### 2. The port

Function for function, in the Rust file's order:

- `evaluate(flag, attributes)`: off first, then the first rule whose conditions all
  match and whose rollout, if any, includes the user, then the default.
- `matches(condition, attributes)`: the attribute's text, then the operator. `equals`,
  `not_equals` and `contains` use the first value and fail without one; `in` and
  `not_in` use every value; the four numeric operators compare `number` of both
  sides.
- `includes(rollout, flagKey, attributes)`: the hash attribute's text has a bucket
  below `percentage * 100`.
- `text(value)`: a string as is, a finite number as `String(value)`, a boolean as
  `true` or `false`; anything else has no text. Rust receives JSON, where `NaN`,
  `Infinity` and `undefined` don't exist (`JSON.stringify` writes `null` or drops
  them), so in TypeScript they have no text either.
- `number(text)`: `null` when `text.trim() !== text`; otherwise `JSON.parse`, kept only
  when it gives a finite number. `serde_json` refuses an out-of-range number such as
  `1e400` where `JSON.parse` gives `Infinity`, so the finite check keeps them equal.
- `bucket(flagKey, value)` and `fnv1a32(bytes)`: offset basis `2166136261`, prime
  `16777619`, `Math.imul(hash ^ byte, 16777619) >>> 0` per byte of
  `new TextEncoder().encode(..)`, then the same over `String(first)`, modulo 10,000.
- Attributes are read with `Object.hasOwn`, so `toString` or `constructor` aren't
  found on the prototype of a plain object.

### 3. Tests

`sdk/src/evaluate.test.ts` reads both fixtures with `readFileSync` and
`import.meta.url` (no JSON import settings needed), and runs one `it` per case, named
after it, so a failure names the case. Plus three direct checks the fixtures can't
hold: a prototype key such as `toString` is missing, `NaN` and `undefined` attributes
fail every operator, and a fall-through across two rollout rules ends on the default.
The fixture already has "a user outside the rollout falls through to the next rule".

### 4. The package

- `sdk/package.json`: `@rs-feature-flags/sdk`, `private: true` (not on npm; `npm pack`
  and path installs still work), `type: module`, `exports` with `types` and `import`
  pointing at `dist/`, `files: ["dist"]`, a `build` script `tsc -p tsconfig.json`, no
  `dependencies`. `tsc` comes from the root `node_modules`, which `npm run` puts on the
  `PATH` from `sdk/` too.
- `sdk/tsconfig.json`: `module` and `moduleResolution` `NodeNext`, so imports carry
  `.js` and the output runs in Node as is; `lib` `ES2022` and `DOM` for `TextEncoder`
  and `Object.hasOwn`; `types: []`, so nothing from Node leaks into the package;
  `declaration`, `rootDir: src`, `outDir: dist`; tests excluded.
- `sdk/src/index.ts` re-exports `evaluate`, `bucket` and the types.
- Root `tsconfig.json` adds `sdk/**/*.ts` to `include`. `.gitignore` adds `/sdk/dist`.

## Risks

- **`.js` imports under the root `bundler` resolution and Vitest.** `./evaluate.js`
  must resolve to the `.ts` file in `tsc`, `vp check` and `vp test`. If Vitest can't,
  the test imports `./evaluate` with no extension, which `NodeNext` allows in a file
  the build excludes.
- **`vp check` on `sdk/dist`.** If a local build gets linted or formatted, `vite.config.ts`
  adds `sdk/dist/**` to the ignore patterns.
- **`tsc` from `sdk/`.** If `npm run build` can't find `tsc`, the script calls
  `../node_modules/.bin/tsc`.

## Known gaps this cycle leaves

- Numbers that JavaScript prints in exponent form, from `1e21` up and below `1e-6`,
  print in full in Rust (`f64`'s `Display`). Neither fixture has one; an attribute
  like that may compare differently on the two sides.
- Integers past `2^53` lose precision in `JSON.parse` before the SDK sees them.

## As-built notes

1. **The root `tsconfig.json` includes `sdk/src/**/*.ts`, not `sdk/**/*.ts`.** With a
   local build on disk, the wider pattern type-checks `sdk/dist/*.d.ts` too. `vp check`
   already skips `sdk/dist`, as git ignores it, so `vite.config.ts` is unchanged.
2. **The prototype check reads an inherited string.** A `toString` lookup passes even
   without `Object.hasOwn`, since prototype members are functions and have no text. The
   test passes `Object.create({ country: "BR" })` and expects the default.
3. **One `ordered` helper for the numeric operators.** TypeScript has no `Ordering`, so
   the four operators pass a test of `-1`, `0` or `1` to `ordered`, which fails when
   either side isn't a number, as Rust's `compare` returning `None` does.
4. **`vp check --fix` sorts `sdk/package.json`'s keys.** The order it leaves is the one
   committed.
