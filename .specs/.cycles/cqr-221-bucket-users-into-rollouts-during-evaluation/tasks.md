# Tasks: Bucket users into rollouts during evaluation

CQR-221. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/bucket-users-into-rollouts-during-evaluation`, cut from
`feat/add-rollout-columns-to-targeting-rules`. One commit per task, with its checkbox
update in the same commit.

- [x] **1. Hash users into buckets**
  - Move CQR-221 to In Progress in Linear when this task starts.
  - Write `tests/fixtures/bucket-cases.json` and its test per approach 1, and see it
    fail to compile.
  - Add `bucket` and `fnv1a32` to `src/evaluation.rs`.
  - Done when: every bucket case passes, and `cargo clippy --all-targets` and
    `cargo fmt --check` are clean.
  - Commit: `feat(CQR-221): hash users into buckets`.
  - Result, 2026-12-06: CQR-221 moved to In Progress. `every_bucket_case_matches` failed
    to compile first: no `bucket` in `app::evaluation`. With `bucket` and `fnv1a32`
    added, all 13 cases of `bucket-cases.json` pass on the first run, so the Rust hash
    agrees with the JavaScript port: `wrapping_mul` and `u32` text behave as
    `Math.imul(..) >>> 0` and `String(..)`. `clippy` and `fmt --check` are clean.

- [x] **2. Serve rollout rules to their share of users**
  - Add `"key"` to every existing fixture case and the rollout cases of approach 3. Add
    the distribution and widening tests and the two HTTP tests of approach 4. See them
    fail.
  - Add `key`, `rollout` and `Rollout` per approach 2, the rollout check in `evaluate`,
    and the two fields in `definition`.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-221): serve rollout rules to their share of users`.
  - Result, 2026-12-06: every existing case got `"key": "checkout-redesign"`, and the
    15 rollout cases of approach 3 bring the fixture to 65. The fall-through case
    writes `"rollout": null` and the older cases leave it out, so both shapes load.
    The new unit tests failed to compile first, and `a_rollout_rule_serves_only_the_users_in_its_share`
    failed at runtime. As-built deltas: the planned hash attribute HTTP test passed
    before the change, since a rule without a rollout serves everyone, so it now also
    sends a user inside by `id` and outside by `company_id`, who must get the
    default. The check is named `includes` rather than `takes`. `cargo test` passes
    144. `clippy` and `fmt --check` are clean.

- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md` and
    `.cycles/README.md`.
  - Commit: `docs(CQR-221): record the as-built rollout evaluation`.
  - Result, 2026-12-06: `architecture.md` gains a CQR-221 block under Evaluation, with
    the hash, the `Rollout` shape and the order of checks, notes `key` and `rollout`
    on the definitions and in `definition`, and counts 144 tests and 65 fixture cases.
    `product.md` says how evaluation serves a rollout. `roadmap.md` marks CQR-221
    implemented. `README.md` adds it to feature 4's progress and moves the build
    status to this branch. `.cycles/README.md` gains this cycle. No admin UI changed.

- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/add-rollout-columns-to-targeting-rules`,
    stacked on #18.
  - Move CQR-221 to In Review and link the PR.
  - Commit: `docs(CQR-221): hand off the cycle`.
  - Result, 2026-12-06: PR #19,
    https://github.com/qreidt/rs-feature-flags/pull/19, against
    `feat/add-rollout-columns-to-targeting-rules`, stacked on #18. CQR-221 is In Review
    with the PR linked. `roadmap.md` and `.cycles/README.md` record the PR.
