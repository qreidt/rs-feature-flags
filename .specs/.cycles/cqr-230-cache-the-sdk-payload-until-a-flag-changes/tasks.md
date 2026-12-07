# Tasks: Cache the SDK payload until a flag changes

CQR-230. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/cache-the-sdk-payload-until-a-flag-changes`, stacked on
`feat/serve-an-environments-flags-at-get-api-sdk-client-key`. One commit per task, with
its checkbox update in the same commit.

- [x] **1. Serve the payload from the cache**
  - Move CQR-230 to In Progress in Linear when this task starts.
  - Write the cache-hit and deleted-connection tests and see the first fail.
  - Add `version` and `bump` in `src/listeners/sdk_payloads.rs`, and wrap the payload
    in `cache::remember`, per approaches 1 and 2.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-230): serve the SDK payload from the cache`.
  - Result, 2026-12-06: CQR-230 moved to In Progress. Against CQR-229's handler the
    cache-hit test failed, with the quiet flag in the second payload; with
    `cache::remember` it passes, and the `sdk:payload:{id}:0` entry is there.
    `remember` takes the key as `&str`. The deleted connection's key is a 404 on the
    next request. `cargo test` runs 193 tests. `clippy` and `fmt --check` are clean.

- [x] **2. Bump the version on every write a payload reads**
  - Write the write tests of approach 5 and see them fail.
  - Add the 12 listeners and the toggle's bump, per approaches 3 and 4.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-230): rebuild the SDK payload after a flag changes`.
  - Result, 2026-12-06: the 8 write tests failed first. None of the three risks
    happened: listeners run in tests though the test transaction never commits;
    discovery finds the listeners `bump_on!` writes; and `cache::get` reads the
    counter as `i64`. Without its direct `bump()`,
    the toggle test still fails, which confirms approach 4. The moved rule shows up
    after the reorder's transaction. `cargo test` runs 201 tests. `clippy` and
    `fmt --check` are clean.

- [x] **3. Check it on the dev server**
  - Walk through approach 6.
  - Record anything that differs from the plan as an as-built note in `plan.md`.
  - Commit: `docs(CQR-230): record the dev server check`.
  - Result, 2026-12-06: on `localhost:8000`, turning `max-upload-mb` on in
    `development` from the flag page showed up on the next `curl`. To see the cache
    itself, `welcome-message`'s default was changed with SQL, which fires no events:
    the next `curl` still served "Welcome back!", and turning `max-upload-mb` off
    brought in both changes. The default was restored with SQL and two more toggles,
    and the payload is back to the seeded one. As-built notes 1 to 3 in `plan.md`.

- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`. No admin UI changes this cycle.
  - Commit: `docs(CQR-230): record the as-built payload cache`.
  - Result, 2026-12-06: `architecture.md` gains a CQR-230 block under Evaluation, the
    counter in the layout, the 201-test count and a known gap for writes without
    events. `product.md`, the roadmap (PR #26), the specs README and the cycles index
    follow.

- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against
    `feat/serve-an-environments-flags-at-get-api-sdk-client-key`, stacked on #25.
  - Move CQR-230 to In Review and link the PR.
  - Commit: `docs(CQR-230): hand off the cycle`.
  - Result, 2026-12-06: PR #26 is open against
    `feat/serve-an-environments-flags-at-get-api-sdk-client-key`. CQR-230 is In Review
    with the PR linked.
