# Tasks: List, create and delete API keys at /api-keys

CQR-228. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/list-create-and-delete-api-keys`, stacked on
`feat/add-the-api-keys-table-and-api-key-model`. One commit per task, with its checkbox
update in the same commit.

- [x] **1. List, issue and delete API keys**
  - Move CQR-228 to In Progress in Linear when this task starts.
  - Add `api_keys::index`, `create`, `store` and `destroy`, `NewApiKey` and the routes,
    per approach 1.
  - Add `ApiKeys/Index.tsx` and `ApiKeys/Create.tsx` with their headings only, since the
    tests' `component(..)` checks need the files, then the tests of approach 3.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-228): list, issue and delete API keys`.
  - Result, 2026-12-06: CQR-228 moved to In Progress. The handler compiled as sketched,
    with `Environment::find_or_fail` after the `exists` rule. The first risk didn't
    happen: the list gets the flash after a form post. `tests/api_keys.rs` gains 8
    tests, 17 in all. The flash test reads the secret from `page().flash` and checks
    that `find_by_secret` resolves it, then calls `reload()`, which keeps the session,
    to see the flash gone. `each(..)` over the keys needs `etc()` to check only the
    missing fields. `cargo test` passes 219. `clippy` and `fmt --check` are clean.

- [x] **2. Build the key list and create form**
  - Add the types and both pages, per approach 2.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-228): build the API keys list and create form`.
  - Result, 2026-12-06: as planned. The callout is a green-tinted box with the key's
    name as a `Subheading`, the warning as `Text`, and the secret in a `code` that
    breaks anywhere, beside the shared `CopyButton`. The delete column's header is
    screen-reader text, "Actions". `vp fmt` reflowed one description in `Create.tsx`.
    All seven gates pass: `cargo test` 219, `npm test` 156, and `clippy`,
    `fmt --check`, `types:check`, `check` and `build` clean.

- [ ] **3. Check it in the browser**
  - Walk through approach 4.
  - Record anything that differs from the plan as an as-built note in `plan.md`.
  - Commit: `docs(CQR-228): record the browser check`.

- [ ] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `features/admin-ui/README.md`, `product.md`, `roadmap.md`,
    `.specs/README.md` and `.cycles/README.md`. The sidebar's API keys item leaves the
    known gaps.
  - Commit: `docs(CQR-228): record the as-built API keys pages`.

- [ ] **5. Open the PR and update Linear**
  - Push the branch and open a PR against
    `feat/add-the-api-keys-table-and-api-key-model`, stacked on #29.
  - Move CQR-228 to In Review and link the PR.
  - Commit: `docs(CQR-228): hand off the cycle`.
