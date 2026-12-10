# Tasks: Add flag revisions and read live state from the published one

CQR-244. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/add-flag-revisions`, cut from `feat/scope-connections-and-keys`. One
commit per task, with its checkbox update in the same commit.

- [x] **1. Add revisions and give every flag its first one**
  - Move CQR-244 to In Progress in Linear when this task starts.
  - Write the `tests/flag_revisions.rs` model tests from the plan (first revision,
    factory, rows joining the live revision, numbering, one draft, origins, cascade),
    and see them fail.
  - Add both migrations, `FlagRevision`, the new columns on `Flag`, `FlagEnvironment`
    and `TargetingRule`, the `creating` hook, `revisions::create_first`, its listener,
    the seeder call and `flags::store`'s creator, per approaches 1 to 3.
  - Done when: the new tests pass and the Rust gates compile.
  - Commit: `feat(CQR-244): add flag revisions`.
  - Result, 2026-12-09: seven model tests in `tests/flag_revisions.rs` pass, and the whole suite stays green. The toggle's upsert moved to the new unique pair here, since the old index is gone. Pointing a new flag at revision 1 is a query update that keeps `updated_at`: a model update refreshed it even when given the old value, which reordered the flags list.

- [x] **2. Read live state through the published revision**
  - Write the invisibility, origin id, default value and seeded payload tests from the
    plan, and see them fail.
  - Move `flag_definitions`, `flags::show`, `index`, `update`, `evaluations::store`,
    the toggle, the rule writes and the pages onto the live revision, per approaches 4
    and 5, and update the existing tests' prop paths.
  - Migrate the scratch database `rs-ff-backfill` and compare its three payloads with
    the ones saved before the cycle. Migrate the local database. Check the flag page,
    the list and Test attributes in the built-in browser as the seeded admin.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-244): read live state from the published revision`.
  - Result, 2026-12-10: four tests in `tests/flag_revisions.rs` (a draft changes no payload, API answer, flag page, list badge or Test attributes; rules go out under their origin ids; editing the default value updates the live revision) and one in `tests/sdk_payloads.rs` (the seeded development payload, as served before). They were written after the code, so the origin id test was checked to fail with `rule.id` put back. `Flag::flag_environments` is gone; `Flag::live_rows()` reads the loaded live revision's rows. The flag page gets a `live` prop. 341 cargo tests and 556 npm tests pass, with all seven gates. The scratch database's three payloads and the local database's two are byte for byte the same after migrating. The flags list, the flag page and Test attributes look as before at 1024 px, with no console errors.

- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-244): record the as-built revisions`.
  - Result, 2026-12-10: `architecture.md` has a CQR-244 block under Data and one under
    Evaluation, notes in the older blocks it changes, 341 cargo and 160 npm tests, and
    two known gaps: a just-created flag's model has no pointer yet, and `flags::update`
    writes the default value twice until CQR-246. `product.md`, `roadmap.md` (a feature 8
    table, and feature 7 as one PR) and `.specs/README.md` say feature 8 is in progress.
    `.cycles/README.md` adds this cycle, `features/admin-ui/README.md` a line on the
    badges. Feature 7's PRs #32 to #41 were closed in favor of #42,
    `feat/projects-and-roles`, which ends at the same commit, so task 4's PR targets
    that branch instead.

- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/scope-connections-and-keys`, stacked
    on #41.
  - Move CQR-244 to In Review and link the PR.
  - Commit: `docs(CQR-244): hand off the cycle`.
  - Result, 2026-12-10: pushed `feat/add-flag-revisions` and opened
    [PR #43](https://github.com/qreidt/rs-feature-flags/pull/43) against
    `feat/projects-and-roles`, stacked on #42, which replaced #32 to #41 and ends at the
    same commit as `feat/scope-connections-and-keys`. CQR-244 is In Review with the PR
    linked. Not merged.
