# Request: Load flags in the SDK client

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-233](https://linear.app/cqr/issue/CQR-233/load-flags-in-the-sdk-client), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 7 of 7 for feature 5, SDK connections. Created 2026-12-05. |
| **Branch**       | `feat/load-flags-in-the-sdk-client`, cut from `feat/port-evaluate-to-the-typescript-sdk` at `449c604`. The PR targets that branch, stacked on #27. |
| **User framing** | "Start implementing each one of them. For each of them: 1. Create a cycle with plan.md and tasks.md 2. Start implementing each task inside the cycle. remember to commit after finishing after each of them 3. Create a PR pointing to the branch from the issue before it." |
| **Type**         | Feature. The SDK's client, and a usage snippet on the connection page.                                                                           |
| **Size**         | Medium. The ticket estimates 3 hours.                                                                                                            |
| **Blocked by**   | [CQR-231](https://linear.app/cqr/issue/CQR-231/port-evaluate-to-the-typescript-sdk), in review as PR #27, below this branch in the stack.        |
| **Blocks**       | Nothing. It closes feature 5.                                                                                                                    |
| **Refined**      | No question round. The ticket's decisions were confirmed with the user on 2026-12-05, and the design page shows the snippet: https://claude.ai/artifact/X6zdPpjZAoaXRpZF5jkCaq |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

The SDK can evaluate a payload, but an app still has to fetch it, keep it and look up
each flag by hand. The connection page doesn't say how to use the key.

## Requested change

From the ticket:

- `sdk/src/client.ts` and its test, exported from `sdk/src/index.ts`.
- The snippet on `SdkConnections/Show.tsx`, and the app URL passed by
  `sdk_connections::show`.

## Decisions (from the ticket)

1. The API:

   ```ts
   import { createClient } from '@rs-feature-flags/sdk';

   const flags = createClient({ apiHost: 'https://flags.example.com', clientKey: 'sdk-…' });
   await flags.load();

   flags.isOn('checkout-redesign', { id: user.id, country: 'BR' });
   flags.getValue('checkout-color', { id: user.id }, 'blue');
   flags.evaluate('checkout-redesign', { id: user.id }); // { value, reason, rule_id? }
   ```
2. `load()` fetches `GET {apiHost}/api/sdk/{clientKey}` and keeps the payload in
   memory. `refresh()` fetches again. Both reject on a network error or a non-2xx
   status, and keep the last good payload.
3. `evaluate` passes the flag's `FlagDefinition` to the step 6 port. A key missing from
   the payload, or any call before `load()` resolves, returns
   `{ value: null, reason: "unknown" }`. `unknown` exists only in the SDK: the server
   never sends it.
4. `getValue(key, attributes, fallback)` returns the fallback when the value is
   `null`, so off and unknown flags fall back to the app's own default, as feature 2
   decided.
5. `isOn` is `getValue(key, attributes, false) === true`.
6. `createClient` takes an optional `fetch`, for tests and for runtimes without a
   global one.
7. No polling and no retries. Pushing changes to apps is feature 11.
8. The connection page from step 3 shows this snippet under "Use it in your app", with
   its own key and the app's URL from config filled in, and a copy button.

## Acceptance criteria

- [ ] `load()` requests `{apiHost}/api/sdk/{clientKey}`, and afterwards the flags in
      `tests/fixtures/sdk-payload.json` evaluate as expected
- [ ] After `load()`, `evaluate`, `getValue` and `isOn` make no request
- [ ] A failed `refresh()` rejects and keeps the previous payload
- [ ] Unknown keys, and calls before `load()`, return reason `unknown`
- [ ] `getValue` returns the fallback for off and unknown flags, and `isOn` is true
      only for the value `true`
- [ ] The connection page shows the snippet with its key and the app URL
- [ ] Browser check: with `npm run dev`, a script using the built SDK and the seeded
      "Example web app" key gets the same value for `checkout-redesign` that "Test
      attributes" shows for the same attributes
- [ ] `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`,
      `npm run types:check`, `npm run check` and `npm test` pass
