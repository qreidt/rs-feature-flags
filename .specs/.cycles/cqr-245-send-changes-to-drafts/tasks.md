# Tasks: Send every flag change to a draft

CQR-245. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/send-changes-to-drafts`, cut from `feat/add-flag-revisions`. One commit
per task, with its checkbox update in the same commit.

- [x] **1. Compare two revisions**
  - Move CQR-245 to In Progress in Linear when this task starts.
  - Write `tests/revision_diff.rs` from the plan and see it fail.
  - Add `Snapshot`, `Change` and `revisions::diff`, per approach 5.
  - Done when: the diff tests pass.
  - Commit: `feat(CQR-245): compare two revisions`.
  - Result, 2026-12-10: eight tests in `tests/revision_diff.rs` pass, with no database. `Snapshot`, `EnvironmentState`, `RuleState`, `Change` and `diff` live in `src/actions/revisions.rs`; moves come from the longest common subsequence of the shared rules. `TargetingRule::rollout()` now builds the `Rollout` that `flag_definitions` built inline, so both read a rule's rollout the same way.

- [x] **2. Send every write to the flag's draft**
  - Write the draft tests in `tests/flag_revisions.rs` and the protected-environment
    test in `tests/roles.rs`, and see them fail.
  - Add `open_draft`, `draft`, `copy_in` and `find_with_rows`, move the six write
    handlers and `flags::update` onto the draft, drop `update_environment`, and teach
    the payload listeners to skip draft rows, per approaches 1 to 3.
  - Update the existing write tests to read the draft.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-245): send every flag change to a draft`.
  - Result, 2026-12-10: six draft tests in `tests/flag_revisions.rs` and the protected-environment test in `tests/roles.rs` pass; the CQR-244 test that wrote the default value to the live revision is gone. `revisions::current` joins the plan's functions: the open draft, or the live revision, for the rule edit form, the flag edit form and the default value check. The payload listeners are a second macro, `bump_if_live_on!`, for rows and rules. 20 older tests read back the draft now, through small helpers in their files, and three payload tests became "waits in the draft" tests with version checks. `changeable_environments` and the page's lock are gone. 353 cargo tests and 556 npm tests pass, with all seven gates.

- [x] **3. Discard a draft, and show it on the flag page**
  - Write the discard and flag page tests, and see them fail.
  - Add `flags::revisions::destroy` and its route, `draft` and `changes` on the flag
    page, the banner, tabs and Discard dialog, Test attributes per tab, and the rule
    pages' and edit form's wording, per approaches 4 and 6.
  - Check the flag page in the built-in browser as the seeded editor and admin, at
    375 px and 1280 px, light and dark: open a draft, switch tabs, test attributes on
    each, discard.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-245): show the draft on the flag page`.
  - Result, 2026-12-10: four tests in `tests/flag_revisions.rs` pass (discard and the next draft, only an open draft discarded and not by a viewer, the page's `draft` and `changes`, Test attributes per revision), and the move test checks the order on the `draft` prop again. `definition` takes the key and default value, so Test attributes reads the shown revision's. Test attributes keeps its results with the revision they ran on, so switching tabs hides them until the next run. "Review and publish" waits for CQR-246, which adds its page. Checked in the built-in browser as the seeded editor on the local database at 1280 px light and dark and 375 px light and dark, with no sideways scroll: turning `staging` on opened draft 2 ("1 change") and left both local payloads byte for byte the same; the editor gets switches in protected `production`; Test attributes served `staging` on the Draft tab and off on the Live tab, which is read-only; Discard's dialog dropped the draft. The local database keeps that discarded revision 2 of `checkout-redesign`. 357 cargo tests and 556 npm tests pass, with all seven gates.

- [x] **4. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-245): record the as-built drafts`.
  - Result, 2026-12-10: `architecture.md` has a CQR-245 block under Data, notes on the CQR-236 policy and the CQR-230 listeners it replaces, 357 cargo tests, and the gaps rewritten: protected environments now wait in the draft, and until CQR-246 a draft can only wait or be discarded. `product.md`, `roadmap.md` (CQR-244 in review as #43, CQR-245 built) and `.specs/README.md` describe drafts. `.cycles/README.md` adds this cycle; `features/admin-ui/README.md` the banner, tabs and Discard, and the protected badge in place of the lock.

- [x] **5. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/add-flag-revisions`, stacked on #43.
  - Move CQR-245 to In Review and link the PR.
  - Commit: `docs(CQR-245): hand off the cycle`.
  - Result, 2026-12-10: pushed `feat/send-changes-to-drafts` and opened
    [PR #44](https://github.com/qreidt/rs-feature-flags/pull/44) against
    `feat/add-flag-revisions`, stacked on #43. CQR-245 is In Review with the PR linked.
    Not merged.
