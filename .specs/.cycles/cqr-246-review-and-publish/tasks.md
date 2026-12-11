# Tasks: Review and publish a draft

CQR-246. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in progress, `[x]`
done.

Branch: `feat/review-and-publish`, cut from `feat/send-changes-to-drafts`. One commit
per task, with its checkbox update in the same commit.

- [x] **1. Publish a draft**
  - Move CQR-246 to In Progress in Linear when this task starts.
  - Write the `reached` tests in `tests/revision_diff.rs` and the publish tests in
    `tests/flag_revisions.rs`, and see them fail.
  - Add `reached`, `Change::environment_id`, `FlagPolicy::publish`,
    `revisions::publish` and `flags::revisions::publications::store` with its route,
    per approaches 1 to 3.
  - Done when: the Rust gates pass.
  - Commit: `feat(CQR-246): publish a draft`.
  - Result, 2026-12-10: three `reached` tests in `tests/revision_diff.rs` and five publish tests in `tests/flag_revisions.rs` pass. `revisions::review` gathers the live revision, the changes and the protected environments reached, for Publish now and the page next. The policy takes a slice, as planned. `PublishRevision` authorizes `FlagPolicy::update` itself, so a viewer gets a 403 before any 404 or 422. 365 cargo tests pass, with the Rust gates.

- [x] **2. Review a revision before publishing**
  - Write the review page tests and the `revision-changes.test.ts` rows, and see them
    fail.
  - Add `flags::revisions::show` and its route, `Flags/Revisions/Show`, the shared
    `rule-sentence` and `discard-draft` components, `lib/revision-changes.ts`, Review
    and publish on the banner and the published notice, per approaches 4 and 5.
  - Check in the built-in browser as the seeded editor and admin, at 375 px and
    1280 px, light and dark: review a draft, see Publish blocked by `production` as the
    editor, publish as the admin, and see the flag page after it.
  - Done when: all seven gates pass.
  - Commit: `feat(CQR-246): review a draft before publishing it`.
  - Result, 2026-12-10: two review page tests in `tests/flag_revisions.rs` and ten rows in `resources/js/lib/revision-changes.test.ts` pass; the Vitest rows were written with the code. `revision-changes.ts` also has `rolloutText` and `blockedMessage`; `components/revision-status-badge.tsx` (Live, Draft, Published, Discarded) joins the plan's shared components for CQR-247. The banner shows viewers "Review changes". Checked in the built-in browser on the local database at 1280 px and 375 px, light and dark, with no sideways scroll: as the editor, draft 3 turned `staging` and protected `production` on, and its review listed both switches, "Unchanged" for development, and Publish disabled with "An admin has to publish changes to production"; as the admin, Publish with a comment opened the flag page on "Published revision 3" and the staging payload served the flag. Draft 4 turned both back off and the admin published it, so both local payloads are byte for byte as before the cycle; the local database keeps revisions 3 and 4. The dev server's Tailwind missed classes from files created while it ran until they were touched; the production build had them. 367 cargo tests and 170 npm tests pass, with all seven gates.

- [x] **3. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`, `product.md`, `roadmap.md`, `.specs/README.md`,
    `.cycles/README.md` and `features/admin-ui/README.md`.
  - Commit: `docs(CQR-246): record the as-built review and publish`.
  - Result, 2026-12-10: `architecture.md` has a CQR-246 block under Data, 367 cargo and 170 npm tests, the protection gap closed for the default value, and two new gaps: the review always compares with the live revision, and the dev server's Tailwind can miss classes in new files. `product.md`, `roadmap.md` (CQR-245 in review as #44, CQR-246 built) and `.specs/README.md` describe review and publish. `.cycles/README.md` adds this cycle; `features/admin-ui/README.md` the review page and the published notice.

- [x] **4. Open the PR and update Linear**
  - Push the branch and open a PR against `feat/send-changes-to-drafts`, stacked on
    #44.
  - Move CQR-246 to In Review and link the PR.
  - Commit: `docs(CQR-246): hand off the cycle`.
  - Result, 2026-12-10: pushed `feat/review-and-publish` and opened
    [PR #45](https://github.com/qreidt/rs-feature-flags/pull/45) against
    `feat/send-changes-to-drafts`, stacked on #44. CQR-246 is In Review with the PR
    linked. Not merged.
