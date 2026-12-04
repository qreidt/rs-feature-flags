# Plan: Catalyst kit dependencies and components

CQR-196, with CQR-197 folded in. Refined 2026-12-04. The decisions are at the end of
[`request.md`](./request.md).

**Size:** small. Two tickets, one branch, one PR. No user-visible change: nothing renders
a Catalyst component until CQR-200.

## What changes

The delta from the current state in [`architecture.md`](../../architecture.md):

| Area                         | Today                         | After this cycle                                                                 |
|------------------------------|-------------------------------|----------------------------------------------------------------------------------|
| `package.json` dependencies  | No UI kit packages            | `@headlessui/react` 2.2.x, `motion` 15.x, `clsx` 2.1.x, `@heroicons/react` 2.2.x |
| `resources/js/components/`   | Does not exist                | `catalyst/` with the kit's 27 components                                         |
| `catalyst/link.tsx`          | Does not exist                | Copied as shipped, a plain `<a>`. CQR-198 routes it through Inertia             |
| `.specs/`                    | `.cycles/` only               | Canonical hub seeded: `README.md`, `product.md`, `architecture.md`, `roadmap.md`, `features/admin-ui/README.md` |

## Approach

### 1. Install the packages

```bash
npm install @headlessui/react motion clsx @heroicons/react
```

npm resolves the latest of each with a caret range, which gives `motion` 15.0.1 (decision
2). Check the result with `npm ls`: one copy of `react` and `react-dom`, no peer warnings,
and no `remix` pulled in by motion's optional peer.

### 2. Copy the components

Copy the 27 files in the kit's `typescript/` folder to `resources/js/components/catalyst/`.
They import each other with relative paths, so the folder name doesn't matter to them.
`link.tsx` stays as shipped. Wiring it to Inertia is CQR-198.

### 3. Bring the kit up to the repo's checks

`npm run check` runs Vite Plus with the settings in `vite.config.ts`:

- **Format:** 4-space indent, single quotes, print width 120. The kit uses 2 spaces and no
  semicolons, so every file will be reformatted. `npm run check:fix` does it, and the
  CQR-197 ticket accepts formatting-only changes.
- **Lint:** `denyWarnings`, `typeAware` and `typeCheck` are all on, so a single warning
  in a kit file fails the check. What the kit trips is unknown until the first run.

The rule for lint findings: fix each one in place with the smallest change that keeps
the markup and behavior. Record every fix as an as-built note at the end of this file.
If a finding can only be fixed by changing behavior, stop and ask. Do not add the folder
to `lint.ignorePatterns`. The components are meant to be edited, and an ignore would hide
every later edit from the linter too.

### 4. Prove it

- `npm run types:check` type-checks all 27 files under the repo's strict `tsconfig.json`.
  This is where `motion` 15 proves its imports: `navbar.tsx` and `sidebar.tsx` import
  `LayoutGroup` and `motion` from `motion/react`.
- `npm run check` passes.
- `npm run build` passes. It bundles none of the kit yet, since nothing imports it, so it
  is a smoke check only.

### 5. Bring `.specs/` to as-built

The canonical docs were written during refinement as the intended state. At the end of
the build, mark the kit dependencies and components as implemented, with the versions
npm actually resolved, and record any lint fixes as as-built deltas.

## Out of scope

- `link.tsx` routing through Inertia (CQR-198), the Inter font (CQR-199), and any layout
  or page that uses the components (CQR-200 to CQR-202).
- The kit's JavaScript copy and its Next.js demo app.
- Checking that the sidebar and navbar animations still work on `motion` 15. Nothing
  renders them until CQR-200, which owns that check.
- `cargo` changes. No Rust file is touched.

## Risks

- **`motion` 15 is a day old.** It is three majors past the kit's tested `^12.38.0`. The
  type check covers the imports, not the runtime animation. Fallback: `npm install
  motion@^12`, which resolves to 12.43.0.
- **Lint may force edits to kit files.** Each edit is a divergence from the shipped kit,
  so each one gets recorded.
- **Reformatting touches all 27 files.** Comparing against a future kit ZIP needs that
  ZIP formatted with the repo's settings first.

## Delivery

- Branch `feat/add-catalyst-ui-kit-dependencies`, after the `cycle` commit `24b6cb2`.
- Commits in the style `feat(CQR-196): …`, `feat(CQR-197): …` and `docs(CQR-196): …`.
- The repo has no git remote yet, so there is no PR to open. Merging into `master` is the
  user's call when the tasks are done.

## As-built notes

1. **Task 1 resolved the versions the plan expected.** `@headlessui/react` 2.2.10,
   `motion` 15.0.1, `clsx` 2.1.1 and `@heroicons/react` 2.2.0, with caret ranges in
   `package.json`. `motion` 15 brings `framer-motion` 15.0.1 as its runtime. One copy of
   React 19.3.0, no peer-dependency warnings, and motion's optional `remix` peer was not
   installed.

2. **The local Node is older than the project requires.** The machine runs Node 22.14.0.
   `package.json` and `vite-plus` 1.8.0 require `^22.18.0`, and
   `@voidzero-dev/vite-plus-core` requires `^22.18.0` on the 22 line. npm printed
   `EBADENGINE` warnings for all three. This predates the cycle. If `npm run check` or
   `npm run build` fails in tasks 4 and 5, upgrade Node before touching kit code.

3. **`npm audit` reports 2 high findings, neither from this cycle.** Both come from the
   starter's `vgpu` package, which depends on `@modelcontextprotocol/server` below 2.3.0.
   `vgpu` only serves the Welcome page's terrain, and CQR-202 removes it.

4. **Task 3 used `vp fmt` on the folder, not `npm run check:fix`.** `check:fix` also
   applies lint autofixes, which would have mixed task 4's changes into the formatting
   commit. The formatting changed no tokens: 25 files are identical after normalizing
   whitespace, quotes, semicolons and trailing commas, and `navbar.tsx` and
   `sidebar.tsx` differ only by parentheses around single-line JSX.

5. **`input.tsx`: `no-redundant-type-constituents`, 7 warnings.** The kit declared
   `const dateTypes = ['date', …]` without `as const`, so `DateType` was plain `string`
   and swallowed every literal in the `type` prop's union. The prop accepted any string.
   The fix declares `DateType` as the literal union and types the array as
   `readonly string[]`, checked with `satisfies DateType[]`, so `dateTypes.includes()`
   keeps working unchanged. Runtime is identical. The `type` prop now rejects strings
   outside its list, such as `"color"` or `"file"`, which is what the kit's union
   intended.

6. **`pagination.tsx`: `no-base-to-string` and `restrict-template-expressions`, 2
   warnings.** `PaginationPage` builds `aria-label={`Page ${children}`}` from
   `ReactNode` children, which renders `Page [object Object]` for an element. The fix
   types `children` as `string | number` and makes it required, instead of
   `React.PropsWithChildren`. Runtime is identical. A page number passed as an element
   is now a type error.

7. **No merge commit. The branch became `main`.** The plan ended with a merge into
   `master`. Before it ran, `feat/add-catalyst-ui-kit-dependencies` was renamed to
   `main`, outside this session. The user then chose `main` as the new default branch.
   `master` held only `42086a5`, the starter commit, which is already in `main`, so it
   was deleted with `git branch -d`. The repo's default branch is `main` from here on.
