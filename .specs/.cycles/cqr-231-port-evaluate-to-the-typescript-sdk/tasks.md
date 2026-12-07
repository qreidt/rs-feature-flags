# Tasks: Port evaluate to the TypeScript SDK

CQR-231. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/port-evaluate-to-the-typescript-sdk`, stacked on
`feat/cache-the-sdk-payload-until-a-flag-changes`. One commit per task, with its
checkbox update in the same commit.

- [x] **1. Port evaluate and bucket**
  - Move CQR-231 to In Progress in Linear when this task starts.
  - Write `sdk/src/evaluate.test.ts` and see it fail with no `evaluate.ts`.
  - Add the types and the port, per approaches 1 and 2, and `sdk/**/*.ts` to the root
    `tsconfig.json`.
  - Done when: every case of both fixtures passes, and `npm run types:check`,
    `npm run check` and `npm test` pass.
  - Commit: `feat(CQR-231): port evaluate and bucket to TypeScript`.
  - Result, 2026-12-06: CQR-231 moved to In Progress. The test failed first, unable to
    import `./evaluate.js`. Approach 3's prototype check changed while writing it: a
    `toString` lookup would pass without `Object.hasOwn`, since prototype members are
    functions and have no text, so the test uses an inherited `country` string
    instead. The four numeric operators share one `ordered` helper rather than Rust's
    `compare` and `Ordering`. All 86 SDK tests pass: the 65 evaluation cases, the 13
    bucket cases and 8 direct checks. The first risk didn't happen: `tsc`, `vp check`
    and `vp test` all resolve `./evaluate.js` to the `.ts` file. `npm test` runs 143
    tests in the repo. `types:check` and `check` pass.

- [x] **2. Package the SDK**
  - Add `sdk/package.json`, `sdk/tsconfig.json` and `sdk/src/index.ts`, and
    `/sdk/dist` to `.gitignore`, per approach 4.
  - Run `npm run build` in `sdk/` and import `dist/index.js` from Node to evaluate one
    flag.
  - Done when: `dist/index.js` and `dist/index.d.ts` exist, the package has no
    `dependencies`, and all seven gates pass with `dist/` on disk.
  - Commit: `feat(CQR-231): package the SDK as @rs-feature-flags/sdk`.
  - Result, 2026-12-06: `npm run build` in `sdk/` found the root `tsc` and wrote
    `dist/index.js`, `dist/index.d.ts` and the evaluator's two files. Node imported
    `dist/index.js` as is and evaluated the four flags of `sdk-payload.json`. `npm pack
    --dry-run` packs only `dist/` and `package.json`, 2.5 kB, and the package has no
    `dependencies`. The root include narrowed to `sdk/src/**/*.ts`, and `vp check --fix`
    sorted `package.json`; as-built notes 1 and 4. All seven gates pass with `dist/` on
    disk: 201 Rust tests, both fixtures still among them, and 143 Vitest tests.

- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`.
  - Commit: `docs(CQR-231): record the as-built TypeScript evaluator`.
  - Result, 2026-12-06: `architecture.md` gains an SDK row in the stack, `sdk/` in the
    layout, a CQR-231 block under Evaluation with the exponent-notation gap, and the
    SDK in the `types:check` and `npm test` rows, 143 tests. `product.md`, the roadmap
    (PR #27), the specs README and the cycles index follow.

- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against
    `feat/cache-the-sdk-payload-until-a-flag-changes`, stacked on #26.
  - Move CQR-231 to In Review and link the PR.
  - Commit: `docs(CQR-231): hand off the cycle`.
  - Result, 2026-12-06: PR #27 is open against
    `feat/cache-the-sdk-payload-until-a-flag-changes`. CQR-231 is In Review with the PR
    linked.
