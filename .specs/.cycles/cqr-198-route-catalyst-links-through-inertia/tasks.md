# Tasks: Inertia links and the Inter font

CQR-198, with CQR-199 folded in. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in
progress, `[x]` done.

Branch: `feat/route-catalyst-links-through-inertia`. One commit per task, with its checkbox
update in the same commit.

- [x] **1. Route `link.tsx` through Inertia (CQR-198)**
  - Replace the kit's `<a>` with Inertia's `Link`, props typed `InertiaLinkProps`, ref
    typed `React.ForwardedRef<HTMLAnchorElement>`, inside `Headless.DataInteractive`.
  - Delete the kit's TODO comment.
  - If a kit component fails the type check, narrow the props in `link.tsx`. No casts. If
    only an edit to another kit file would fix it, stop and ask.
  - Done when: `npm run types:check` and `npm run check` pass, and `link.tsx` has no
    `as` cast.
  - Commit: `feat(CQR-198): route Catalyst links through Inertia`.
  - Result, 2026-12-04: `link.tsx` is Catalyst's documented Inertia example, formatted to
    the repo's style, with the TODO removed. `InertiaLinkProps` type-checks against all
    seven components that derive props from `typeof Link`, with no narrowing and no
    casts. `types:check` and `check` pass. CQR-198 and CQR-199 moved to In Progress, with
    a comment on each.

- [x] **2. Add the app-URL check with unit tests (CQR-198)**
  - Add `resources/js/lib/app-href.ts` with `isAppHref(href, origin)`, following the
    table in `plan.md`, approach 2.
  - Add `resources/js/lib/app-href.test.ts`, one `it.each` row per table row, importing
    from `vite-plus/test`.
  - Add the `test` script to `package.json`. Check `vp test --help` to decide between
    `vp test` and `vp test run`.
  - Done when: `npm test` runs once, exits 0 and reports every row, and
    `npm run types:check` and `npm run check` pass.
  - Commit: `feat(CQR-198): add the app URL check for Catalyst links`.
  - Result, 2026-12-04: `vp test --help` says it runs once by default, so the script is
    `"test": "vp test"`, with no `run`. It needed no test-only config: the app's Vite
    plugins didn't get in the way. `isAppHref` resolves paths and queries with `new URL`
    too, which catches `/\host`, a form browsers read as another origin. The test has 15
    rows: the plan's table plus `/\example.com/docs` and `https://` on the app's host,
    both not app URLs. `npm test` passes all 15 in 241 ms, and `types:check` and `check`
    pass.

- [x] **3. Warn in development about non-app links (CQR-198)**
  - In `link.tsx`, add a `useEffect` guarded by `import.meta.env.DEV` that warns when the
    `href`, or a `UrlMethodPair`'s `url`, fails `isAppHref` against
    `window.location.origin`, or when `download` is set.
  - Depend on the `href` and `download` values only, so the warning doesn't repeat on
    every render.
  - Import the check as `../../lib/app-href`.
  - Done when: `npm run types:check`, `npm run check` and `npm run build` pass. No page
    imports the kit until CQR-200, so the bundle can't show yet that the warning drops
    out of production. That check moves to CQR-200.
  - Commit: `feat(CQR-198): warn in development about non-app Catalyst links`.
  - Result, 2026-12-04: the hook itself is chosen by `import.meta.env.DEV`, instead of a
    guard inside the effect. See as-built note 1 in `plan.md`. One warning covers both
    cases, a non-app `href` and `download`. `types:check`, `check` and `build` pass. The
    build has the same 646 modules and the same `app.js` size as before, since no page
    imports the kit yet.

- [x] **4. Switch the app font to Inter (CQR-199)**
  - `app.html`: load `https://fonts.bunny.net/css?family=inter:400,500,600,700` instead of
    the Instrument fonts.
  - `app.css`: `--font-sans` is Inter with the current fallbacks, add
    `--font-sans--font-feature-settings: 'cv11'`, remove `--font-serif`.
  - `app.tsx`: progress bar color `#71717a`.
  - Check in a browser that text renders in Inter with a single-storey `a`. If `cv11`
    doesn't apply, switch to `https://rsms.me/inter/inter.css` and record an as-built note.
  - Done when: no file references the Instrument fonts, `npm run build` passes and the
    browser check holds.
  - Commit: `feat(CQR-199): switch the app font to Inter`.
  - Result, 2026-12-04: bunny.net's Inter loaded but ignored `cv11`, so the fallback
    applied: `app.html` loads `https://rsms.me/inter/inter.css` and `--font-sans` starts
    with `InterVariable`. Checked on the running app at `http://localhost:8000`: the body
    computes `font-feature-settings: "cv11"`, only `InterVariable 100 900` loads, and a
    probe renders the single-storey `a`. See as-built notes 3 and 4 in `plan.md`. The
    progress bar is `#71717a`. No file outside `.specs/` mentions the Instrument fonts or
    bunny.net. `check` and `build` pass.

- [x] **5. Run every gate**
  - `npm run types:check`, `npm run check`, `npm test`, `npm run build`, and `cargo test`,
    since the Rust server renders `app.html`.
  - Done when: all pass, or a gate that can't run locally, such as `cargo test` without a
    database, is recorded in `plan.md` with the reason.
  - Commit: `chore(CQR-198): run the quality gates`, only if this task changed a file.
  - Result, 2026-12-04: all five pass. `types:check` clean. `check`: 42 files formatted,
    no warnings in 34. `test`: 15 of 15. `build`: 646 modules. `cargo test`: the Welcome
    page renders and `/api/version` reports the version, with the local PostgreSQL on
    5432. The dev server was stopped first, so `cargo` could rebuild the binary on
    Windows. No file changed apart from this checklist.

- [x] **6. Update `.specs/` to as-built (mandatory)**
  - `features/admin-ui/README.md` and `architecture.md`: move Inertia links and Inter from
    intended to implemented, add `npm test` to the quality gates, and describe
    `resources/js/lib/`.
  - `roadmap.md`: mark CQR-198 and CQR-199 done.
  - `.specs/README.md`: refresh the current status and the build status.
  - `.cycles/README.md`: set this cycle's status to implemented, with a short summary.
  - `plan.md`: record each as-built delta, `link.tsx` included, since it's a kit file.
  - Commit: `docs(CQR-198): record the as-built Inertia links and Inter font`.
  - Result, 2026-12-04: all five docs updated, marked implemented but not merged. The
    as-built notes in `plan.md` were written with the tasks that caused them, notes 1 to
    5. `architecture.md` also gains a known gap: Tailwind scans `.specs/`.

- [x] **7. Update Linear**
  - Move CQR-198 and CQR-199 to In Progress when task 1 starts, with a comment on each
    that they ship together on this branch.
  - Comment on CQR-200: Sign out can be a `DropdownItem` with `method="post"`, Catalyst
    links are for app URLs only, external links are plain `<a>` tags, and the production
    bundle should carry no `isAppHref` code once the shell imports the kit.
  - Move CQR-198 and CQR-199 to Done when the branch merges.
  - Result, 2026-12-04: both tickets moved to In Progress, with a comment each, when task
    1 started. The CQR-200 comment is posted, and both tickets have an
    implementation-status comment. Moving them to Done waits for the merge into `main`,
    so this task stays in progress.
  - Merged 2026-12-04: `main` fast-forwarded to `2b63584`, and CQR-198 and CQR-199 moved
    to Done the same day.

- [x] **8. Hand off**
  - The repo has no git remote, so there is no PR. Report the branch, the commits and the
    as-built notes, and leave the merge into `main` to the user.
  - Result, 2026-12-04: handed off on `feat/route-catalyst-links-through-inertia`, 10
    commits ahead of `main` with this one. Code changes: 7 files, 76 lines added and 20
    removed. The merge is the user's call. An untracked `.claude/launch.json`, the dev
    server config used for the font check, is left out of the branch.
