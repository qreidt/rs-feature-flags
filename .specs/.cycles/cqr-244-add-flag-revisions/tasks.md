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

- [ ] **2. Read live state through the published revision**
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

- [ ] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-244): record the as-built revisions`.

- [ ] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/scope-connections-and-keys`, stacked
    on #41.
  - Move CQR-244 to In Review and link the PR.
  - Commit: `docs(CQR-244): hand off the cycle`.
