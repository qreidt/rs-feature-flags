# Tasks: Load flags in the SDK client

CQR-233. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/load-flags-in-the-sdk-client`, stacked on
`feat/port-evaluate-to-the-typescript-sdk`. One commit per task, with its checkbox
update in the same commit.

- [x] **1. Add the client**
  - Move CQR-233 to In Progress in Linear when this task starts.
  - Write `sdk/src/client.test.ts` and see it fail with no `client.ts`.
  - Add `createClient`, per approach 1, and export it from `sdk/src/index.ts`.
  - Done when: `npm run types:check`, `npm run check` and `npm test` pass, and
    `npm run build` in `sdk/` exports `createClient`.
  - Commit: `feat(CQR-233): load flags in the SDK client`.
  - Result, 2026-12-06: CQR-233 moved to In Progress. The test failed first, unable to
    import `./client.js`. `load` and `refresh` are one function; the payload is replaced
    only after a 2xx response parses. Beyond approach 3's table, a failed first `load`
    rejects with the status and leaves every key `unknown`. `vi.stubGlobal` is in
    `vite-plus/test`, so the second risk didn't happen. `vp check` denied
    `String(input)` on the fake `fetch`'s `RequestInfo | URL` (`no-base-to-string`),
    so it reads the URL by type. The 10 client tests pass, 153 Vitest tests in the
    repo. `npm run build` in `sdk/` exports `bucket`, `createClient` and `evaluate`, and
    `package.json`'s description mentions loading.

- [x] **2. Show the snippet on the connection page**
  - Add the `app_url` prop and its test, `sdkSnippet` and its test, then the section,
    per approach 2.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-233): show how to use a connection in an app`.
  - Result, 2026-12-06: `sdk_connections::show` adds `app_url` from
    `laravel::config().app.url`, and the test reads the same config. `sdkSnippet` has a
    3-row test. The section sits after the description list: `Subheading` and
    `CopyButton` on one row, the install note, and the snippet in a `pre`. All seven
    gates pass: 202 Rust tests, 156 Vitest tests in the repo.

- [x] **3. Check it in the browser**
  - Walk through approach 4.
  - Record anything that differs from the plan as an as-built note in `plan.md`.
  - Commit: `docs(CQR-233): record the browser check`.
  - Result, 2026-12-06: a Node script with the built SDK and the seeded "Example web
    app" key loaded `localhost:8000` and evaluated `checkout-redesign`: `BR`/`u_1` true
    by rule 1, `US`/`u_1` and `US`/`u_8121` true by rule 2, `US`/`u_1842` false by
    default. "Test attributes" on the flag page showed the same for `development`, each
    time. `getValue("max-upload-mb", {}, 10)` gave 10, the flag being off, and `nope`
    was `unknown`. The connection page shows "Use it in your app" with the key and
    `http://localhost:8000`, light and dark, and Copy wrote the snippet exactly
    (clipboard stubbed). As-built notes 1 to 3 in `plan.md`.

- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `features/admin-ui/README.md`, `product.md`, `roadmap.md`,
    `.specs/README.md` and `.cycles/README.md`. Feature 5 is complete, in review.
  - Commit: `docs(CQR-233): record the as-built SDK client`.
  - Result, 2026-12-06: `architecture.md` gains a CQR-233 block under Evaluation and the
    202 and 156 test counts. The admin UI spec describes the snippet section. `product.md`
    describes the client in feature 5. The roadmap marks features 4 and 5 in review
    (PR #28), and the specs README moves feature 5 to implemented, in review. The
    cycles index follows.

- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/port-evaluate-to-the-typescript-sdk`,
    stacked on #27.
  - Move CQR-233 to In Review and link the PR.
  - Commit: `docs(CQR-233): hand off the cycle`.
  - Result, 2026-12-06: PR #28 is open against `feat/port-evaluate-to-the-typescript-sdk`.
    CQR-233 is In Review with the PR linked. Feature 5 is complete, in review as PRs #22
    to #28.
