# Tasks: Review a draft under its flag's lock

See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `fix/review-a-draft-under-its-lock`, cut from `main`. One commit per task, with its
checkbox update in the same commit.

- [x] **1. Lock the flag before reviewing its draft**
  - Drop the `#[ignore]` line of `an_editors_publish_never_carries_a_production_change`, and see
    it fail.
  - Make `revisions::lock` `pub`, and move the review, the authorization, the audit event and the
    webhooks into `store`'s transaction, after the lock.
  - Done when: the test, `cargo test`, `clippy` and `fmt` pass.
  - Commit: `fix(CQR-273): lock the flag before reviewing its draft`.
  - Result, 2026-12-24: the test failed first with "only an admin may publish to production", then
    passed. The late switch now lands in the draft before the review, so the editor's publish
    answers 403 and nothing goes live. Built per the plan. `cargo test` 550 and 6 ignored, `clippy`
    and `fmt` clean.
- [x] **2. Check that the audit log and the webhooks name a late change**
  - Drop the `#[ignore]` line of `a_publish_records_every_change_it_makes_live`, and add
    `a_publish_tells_webhooks_every_change_it_makes_live`. See both fail without task 1's fix.
  - Done when: both pass with the fix, 10 runs in a row, and `cargo test`, `clippy` and `fmt` pass.
  - Commit: `test(CQR-276): check that a publish records and sends a late change`.
  - Result, 2026-12-24: both failed without the fix. The audit event left `production` out, and so
    did the webhooks, which CQR-276 suspected: they got `staging` alone while both went live. With
    the fix, both pass 10 runs in a row. `cargo test` 552 and 5 ignored, `clippy` and `fmt` clean.
- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`: the publish in CQR-246's section. The shared lines wait for CQR-281, per
    the plan.
  - Commit: `docs(CQR-273): record the as-built publish`.
  - Result, 2026-12-24: the `publications::store` entry in CQR-246's section says what runs under the
    lock, and why that covers late changes.
- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `main`.
  - Move CQR-273 and CQR-276 to In Review and link the PR.
  - Commit: `docs(CQR-273): hand off the cycle`.
  - Result, 2026-12-24: opened [#75](https://github.com/qreidt/rs-feature-flags/pull/75) against
    `main`. CQR-273 and CQR-276 are In Review with the PR linked.
