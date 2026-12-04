# Tasks: Catalyst kit dependencies and components

CQR-196, with CQR-197 folded in. See [`plan.md`](./plan.md). Markers: `[ ]` to do, `[-]` in
progress, `[x]` done.

Branch: `feat/add-catalyst-ui-kit-dependencies`. Kit source:
`C:\Users\CaioReidt\Downloads\catalyst-ui-kit`.

- [x] **1. Install the four packages (CQR-196)**
  - Run `npm install @headlessui/react motion clsx @heroicons/react`.
  - Result, 2026-12-04: `@headlessui/react` 2.2.10, `motion` 15.0.1 (with
    `framer-motion` 15.0.1), `clsx` 2.1.1, `@heroicons/react` 2.2.0. 26 packages added.
    `npm ls` exits 0 with one `react` and `react-dom` at 19.3.0. No peer-dependency
    warnings, no `remix`. The install also printed Node engine warnings and `npm audit`
    reports 2 high findings, neither caused by this task. See the as-built notes in
    `plan.md`.
  - Done when:
    - `package.json` lists all four under `dependencies`, and `motion` resolved to 15.x.
    - `npm ls @headlessui/react motion clsx @heroicons/react react react-dom` exits 0 and
      shows one copy of `react` and `react-dom`.
    - The install printed no peer-dependency warnings, and `remix` is not in
      `node_modules`.
  - Commit: `feat(CQR-196): add the Catalyst UI kit dependencies`.

- [x] **2. Copy the 27 components (CQR-197)**
  - Copy every file from the kit's `typescript/` folder to
    `resources/js/components/catalyst/`.
  - Change nothing in this task, `link.tsx` included.
  - Done when: the folder holds the same 27 file names as the kit's `typescript/`.
  - Result, 2026-12-04: 27 files, names and contents identical to the kit (`diff -r`).
    Committed as shipped, so tasks 3 and 4 show up as reviewable diffs on top.

- [x] **3. Format the kit to the repo's style**
  - Run `npm run check:fix`.
  - Done when: `git diff` on the folder shows only whitespace, quote and semicolon
    changes.
  - Result, 2026-12-04: ran `npx vp fmt resources/js/components/catalyst` instead, the
    format step of `check:fix` alone, so lint autofixes stay out of this commit. 27 files
    reformatted. After normalizing whitespace, quotes, semicolons and trailing commas,
    25 files are token-identical to the kit. `navbar.tsx` and `sidebar.tsx` also differ
    by parentheses around JSX that now fits on one line.

- [x] **4. Clear lint findings in the kit**
  - Run `npm run check`.
  - For each finding, make the smallest in-place fix that keeps markup and behavior.
  - Record each fix under "As-built notes" in `plan.md`: file, rule, change.
  - If a finding can only be fixed by changing behavior, stop and ask the user.
  - Do not add the folder to `lint.ignorePatterns` in `vite.config.ts`.
  - Done when: `npm run check` passes.
  - Result, 2026-12-04: the first run found 9 warnings in 2 files, 0 errors. Both fixes
    are type-only and change no runtime behavior. They are as-built notes 5 and 6 in
    `plan.md`. `npm run check` now passes: 39 files formatted, no warnings, lint or type
    errors in 32 files.

- [x] **5. Type-check and build**
  - Run `npm run types:check`, then `npm run build`.
  - Done when: both pass. The type check is the proof that `motion` 15 still exports
    `LayoutGroup` and `motion` from `motion/react`.
  - Commit: `feat(CQR-197): copy the Catalyst components into resources/js/components/catalyst`.
  - Result, 2026-12-04: `tsc --noEmit` passes, so `navbar.tsx` and `sidebar.tsx`
    resolve `LayoutGroup` and `motion` from `motion/react` 15.0.1. `vp build` passes:
    646 modules, `app.css` 155.79 kB (20.32 kB gzip), `app.js` 344.82 kB. No JS from the
    kit is bundled yet, but Tailwind scans `resources/js`, so `app.css` already carries
    the kit's classes. The copy was committed in task 2, so this task's commit holds the
    checklist update only, under a `chore` message.

- [x] **6. Update `.specs/` to as-built (mandatory)**
  - `architecture.md` and `features/admin-ui/README.md`: move the kit dependencies and
    components from intended to implemented, with the versions in `package-lock.json`.
  - `roadmap.md`: mark CQR-196 and CQR-197 done.
  - `.specs/README.md`: refresh the current status and snapshot date.
  - `.cycles/README.md`: set this cycle's status to implemented, with the date and a
    one-paragraph summary.
  - Commit: `docs(CQR-196): record the as-built Catalyst setup`.

- [x] **7. Update Linear**
  - Comment on CQR-196 and CQR-197 that they ship together on this branch, and move both
    to In Progress when task 1 starts. Done 2026-12-04.
  - Comment on CQR-200: `motion` is 15.x, so check the sidebar's current-item animation
    there, and fall back to `motion@^12` if it misbehaves. Done 2026-12-04.
  - Move CQR-196 and CQR-197 to Done when the branch merges. Done 2026-12-04, once the
    branch became `main`.
  - Also done 2026-12-04: an implementation-status comment on CQR-196 and CQR-197.

- [x] **8. Hand off**
  - The repo has no git remote, so there is no PR. Report the branch, the commits and the
    as-built notes, and leave the merge into `master` to the user.
  - Result, 2026-12-04: handed off on `feat/add-catalyst-ui-kit-dependencies`, 9 commits
    ahead of `master`. The user approved the merge the same day. There was no merge
    commit: the branch was renamed to `main` and became the default branch, and `master`
    was deleted. See as-built note 7 in `plan.md`.
