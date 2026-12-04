# `.cycles`: one folder per cycle of work

A cycle is one Linear issue worth of work, in the Linear project
[rs-feature-flags](https://linear.app/cqr/project/rs-feature-flags-d369576b8d31).
Each cycle folder holds the full spec for that work:

1. `request.md`: the brief as received. Nobody edits it after intake, except to fold in
   the decisions of a refinement round.
2. `plan.md`, `scenarios.feature` and `tasks.md`: written by the `refine-request` command
   after one round of questions. `tasks.md` uses the `[ ]`, `[-]` and `[x]` markers.

Name the folder `cqr-<n>-<slug>`, after the Linear issue. If the cycle starts before the
issue exists, name the folder `<slug>` alone and rename it when the issue exists. Work
happens on a `feat/<slug>` branch, and a `cycle` commit on that branch carries the folder.

When the build deviates from the spec, record the deviation as an as-built delta in the
cycle's spec files. Do not rewrite the original brief.

The other files under `.specs/` are the canonical current-state docs, indexed in
[`../README.md`](../README.md). Update them in the same change that ships the code.

## Cycles

- [CQR-196](https://linear.app/cqr/issue/CQR-196/add-catalyst-ui-kit-dependencies), folder
  [cqr-196-catalyst-ui-kit-dependencies/](./cqr-196-catalyst-ui-kit-dependencies/).
  Add the Catalyst UI kit dependencies, step 1 of the Catalyst integration plan, with
  [CQR-197](https://linear.app/cqr/issue/CQR-197) folded in: copy the 27 components into
  `resources/js/components/catalyst/`.
  **Status: refined** on 2026-12-04, branch `feat/add-catalyst-ui-kit-dependencies`. One
  round, six decisions, folded into
  [request.md](./cqr-196-catalyst-ui-kit-dependencies/request.md). `motion` is npm's
  latest, 15.0.1, released the same day and three majors past the kit's tested 12.x.
  This cycle also seeded the canonical `.specs/` docs. 8 tasks in
  [tasks.md](./cqr-196-catalyst-ui-kit-dependencies/tasks.md), none started.
