# Request: Port evaluate to the TypeScript SDK

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-231](https://linear.app/cqr/issue/CQR-231/port-evaluate-to-the-typescript-sdk), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 6 of 7 for feature 5, SDK connections. Created 2026-12-05. |
| **Branch**       | `feat/port-evaluate-to-the-typescript-sdk`, cut from `feat/cache-the-sdk-payload-until-a-flag-changes` at `3129f27`. The PR targets that branch, stacked on #26. |
| **User framing** | "Start implementing each one of them. For each of them: 1. Create a cycle with plan.md and tasks.md 2. Start implementing each task inside the cycle. remember to commit after finishing after each of them 3. Create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. A new TypeScript package in the repo, with no server or UI change.                                                                      |
| **Size**         | Medium. The ticket estimates 3 hours.                                                                                                            |
| **Blocked by**   | [CQR-221](https://linear.app/cqr/issue/CQR-221/bucket-users-into-rollouts-during-evaluation), in review as PR #19, and CQR-229's payload shape, in review as PR #25. Both are below this branch in the stack. |
| **Blocks**       | [CQR-233](https://linear.app/cqr/issue/CQR-233/load-flags-in-the-sdk-client), the client that fetches the payload and calls this `evaluate`.     |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page covers the SDK: https://claude.ai/artifact/X6zdPpjZAoaXRpZF5jkCaq |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

Apps can fetch their payload, but only the Rust server knows how to evaluate it. An
app would have to reimplement the rules, and any difference would serve users the wrong
values.

## Requested change

From the ticket:

- The `sdk/` package: `package.json`, `tsconfig.json`, `src/evaluate.ts`,
  `src/index.ts` and the test.
- The root `tsconfig.json` and `.gitignore`.

## Decisions (from the ticket)

1. The SDK lives in `sdk/` in this repo as the package `@rs-feature-flags/sdk`: ESM,
   TypeScript, no runtime dependencies, so it runs in browsers, Node and edge
   runtimes. It isn't published to npm in v1. Apps install it from the repo path or a
   packed tarball.
2. `sdk/src/evaluate.ts` ports `src/evaluation.rs` line for line, as it stands after
   CQR-221: the same order of checks, the same text for attributes (`String(value)`
   for numbers, which the Rust side already mimics), the same exact-JSON-number check
   for the numeric operators, and the same rollout check after the conditions.
3. `bucket(flagKey, value)` ports CQR-221's double FNV-1a 32-bit hash over UTF-8
   bytes. JavaScript needs `Math.imul` and `>>> 0` to stay in unsigned 32-bit math,
   and `TextEncoder` for the bytes, so a key or id with accents hashes the same on
   both sides.
4. Types mirror the Rust ones and the payload: `Payload`, `FlagDefinition`,
   `RuleDefinition`, `Rollout`, `Condition`, `Operator` and `Evaluation`, whose
   `reason` is `"off" | "rule" | "default"`, with `rule_id` on `rule`. Fields keep
   their snake_case JSON names, so nothing is mapped.
5. `sdk/src/evaluate.test.ts` runs every case in `tests/fixtures/evaluation-cases.json`
   and `tests/fixtures/bucket-cases.json`, the files `cargo test` runs. A change to
   evaluation fails on both sides until both agree.
6. The root `tsconfig.json` includes `sdk/**/*.ts`, so `npm run types:check` covers
   it, and the root `npm test` and `npm run check` pick the folder up as they are.
7. `sdk/package.json` has a `build` script that runs `tsc` with `sdk/tsconfig.json`
   into `sdk/dist`, with type declarations. `sdk/dist` is git-ignored.

## Acceptance criteria

- [ ] Every case in `evaluation-cases.json` and `bucket-cases.json` passes in the
      TypeScript suite
- [ ] A rollout user outside the percentage falls through to the next rule, then the
      default, as in Rust
- [ ] `npm run build` inside `sdk/` writes `dist/index.js` and `dist/index.d.ts`
- [ ] The package has no runtime dependencies
- [ ] `npm run types:check`, `npm run check` and `npm test` pass, and `cargo test`
      still runs both fixtures
