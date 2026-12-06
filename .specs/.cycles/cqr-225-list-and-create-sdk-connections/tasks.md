# Tasks: List and create SDK connections at /sdk-connections

CQR-225. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/list-and-create-sdk-connections`, stacked on
`feat/add-the-sdk-connections-table-and-sdk-connection-model`. One commit per task, with
its checkbox update in the same commit.

- [ ] **1. List and store SDK connections**
  - Move CQR-225 to In Progress in Linear when this task starts.
  - Add `sdk_connections::index`, `create` and `store`, `NewSdkConnection`, the routes
    and the seeder, per approaches 1 and 2.
  - Add `SdkConnections/Index.tsx` and `SdkConnections/Create.tsx` with their headings
    only, since the tests' `component(..)` checks need the files, then the tests of
    approach 4.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-225): list and store SDK connections`.

- [ ] **2. Build the list, the create form and the copy button**
  - Add the `SdkConnection` type, `copy-button.tsx` and both pages, per approach 3.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-225): build the SDK connections list and create form`.

- [ ] **3. Check it in the browser**
  - Walk through approach 5.
  - Record anything that differs from the plan as an as-built note in `plan.md`.
  - Commit: `docs(CQR-225): record the browser check`.

- [ ] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `features/admin-ui/README.md`, `product.md`, `roadmap.md`,
    `.specs/README.md` and `.cycles/README.md`. The sidebar's SDK connections item
    leaves the known gaps.
  - Commit: `docs(CQR-225): record the as-built SDK connections pages`.

- [ ] **5. Open the PR and update Linear**
  - Push the branch and open a PR against
    `feat/add-the-sdk-connections-table-and-sdk-connection-model`, stacked on #22.
  - Move CQR-225 to In Review and link the PR.
  - Commit: `docs(CQR-225): hand off the cycle`.
