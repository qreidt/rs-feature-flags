# Request: Add the Catalyst UI kit dependencies

|                  |                                                                                                                                                                                                                                  |
|------------------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-196](https://linear.app/cqr/issue/CQR-196/add-catalyst-ui-kit-dependencies), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 1 of 7 in the [Catalyst integration plan](https://claude.ai/artifact/FRkUkSYTw1faLVqmVawSME). Created 2026-12-04. |
| **Branch**       | `feat/add-catalyst-ui-kit-dependencies`, cut from `master` at `42086a5` (`init laravel-rust 0.5.1`).                                                                                                                              |
| **User framing** | "Start a cycle for CQR-196." The ticket: install the packages the Catalyst components import, so the kit compiles once it's copied in.                                                                                             |
| **Type**         | Chore. Dependencies only, no source code.                                                                                                                                                                                        |
| **Size**         | Trivial. The ticket estimates 5 minutes.                                                                                                                                                                                         |
| **Blocks**       | [CQR-197](https://linear.app/cqr/issue/CQR-197), copy the components into `resources/js/components/catalyst`.                                                                                                                   |
| **Includes**     | CQR-197, folded into this cycle by decision 4. One branch, one PR, both tickets.                                                                                                                                                 |
| **Refined**      | 2026-12-04, one round of four questions, six decisions. They are folded into the end of this file. There is no `refined-brief.md` for this cycle.                                                                               |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

The admin UI is built on Catalyst, the Tailwind Plus application UI kit (React and
Headless UI). Catalyst is not an npm package. It ships as a ZIP of `.tsx` files that get
copied into the codebase, which is CQR-197. Those files import packages this app doesn't
have, so copying them in before the packages exist breaks `npm run types:check` and
`npm run build`.

## Requested change

From the ticket:

```bash
npm install @headlessui/react motion clsx @heroicons/react
```

## What the kit and the app show

Checked on 2026-12-04 against the kit ZIP in `Downloads/catalyst-ui-kit` (its changelog's
newest entry is 2025-11-18) and against this repo.

**What the 27 kit components import.** Apart from `react` and each other, exactly three
packages:

| Package             | Imported by                       | Demo app range |
|---------------------|-----------------------------------|----------------|
| `@headlessui/react` | 20 of 27 components               | `^2.2.10`      |
| `clsx`              | 23 of 27 components               | `^2.1.1`       |
| `motion`            | `navbar.tsx` and `sidebar.tsx`, as `motion/react` | `^12.38.0`     |

**No kit component imports `@heroicons/react`.** Only the kit's Next.js demo app uses it,
in its `application-layout.tsx` and sample pages, at `^2.2.0`. The ticket includes it for
the app shell's sidebar and button icons, which is CQR-200's work.

**This app today.** React 19.3, Tailwind 4.3, Inertia 3.8. None of the four packages is
in `node_modules`. `package.json` lists every runtime package, types and TypeScript
included, under `dependencies`. `devDependencies` holds only dev-server and build tools.
npm `overrides` pins `vite` to `@voidzero-dev/vite-plus-core`.

**The UI kit page's version list is stale.** It says Headless UI v2.1. The kit's changelog
moved to 2.2.2 on 2025-04-17, and the demo app depends on `^2.2.10`. The demo's
`package.json` is the better source for versions.

**`npm run build` proves little on its own here.** No file imports these packages until
CQR-197, and Vite only bundles what is imported, so the build passes with or without
them. The real proof is CQR-197's `npm run types:check`, once the components exist.

## Scope as briefed

**In:**

- `@headlessui/react`, `motion`, `clsx` and `@heroicons/react` under `dependencies` in
  `package.json`.
- The matching `package-lock.json` update.

**Out:**

- Copying the components. That is CQR-197.
- Any file under `resources/` or `src/`.
- The demo app's own dependencies: `next`, `eslint-config-next`, the prettier plugins and
  `@tailwindcss/postcss`. This app uses `@tailwindcss/vite`.

## Acceptance criteria as briefed

From the ticket:

1. The four packages are listed under `dependencies`.
2. `npm run build` passes.

## Questions to settle before the spec

One round, as `refine-request` asks.

1. **Heroicons now or in CQR-200?** No kit component imports it. Installing it here keeps
   every UI dependency in one change. Moving it to CQR-200 adds it in the same change as
   its first import.
2. **Version ranges.** Take npm's latest with caret ranges, or match the demo app's
   ranges (`^2.2.10`, `^12.38.0`, `^2.1.1`, `^2.2.0`)?
3. **A check that means something.** The build passes without the packages. Add a check
   that `npm install` reports no peer-dependency conflicts with React 19.3, or leave the
   proof to CQR-197's type check?
4. **Fold into CQR-197?** This is one command, and merged alone it leaves four unused
   packages on `master`. One branch and PR for CQR-196 and CQR-197, or keep them apart?
5. **Canonical `.specs/` docs.** This is the repo's first cycle. There is no
   `.specs/product.md`, `architecture.md` or `roadmap.md` for `refine-request` to read.
   Seed them from the roadmap in this cycle, in a cycle of their own, or not yet?

## Decisions of the refinement round

Numbered to match the questions above. Questions 1, 2, 4 and 5 went to the user. Question
3 was settled in refinement, and decision 6 is a consequence of the others.

1. **Heroicons is installed here, as ticketed.** All four UI packages land in one change,
   even though no kit component imports Heroicons and its first use is CQR-200.

2. **`motion` is npm's latest, 15.0.1.** This overrides the demo app's `^12.38.0`. Checked
   on npm the same day: 15.0.0 and 15.0.1 were both published on 2026-12-04, three majors
   past the kit's tested version, and the newest 12.x is 12.43.0. `motion@15.0.1` still
   exports `./react`, its React peer range is `^18.0.0 || ^19.0.0`, and its new `remix`
   peer is optional. The other three packages' latest versions already sit inside the
   demo's ranges: `@headlessui/react` 2.2.10, `clsx` 2.1.1, `@heroicons/react` 2.2.0.

   Accepted risk: the type check proves the `LayoutGroup` and `motion` imports still
   exist. It does not prove the sidebar and navbar animations behave the same. Nothing
   renders them until CQR-200, so that check moves there, with `motion@^12` as the
   fallback.

3. **The install is checked with `npm ls`.** One React copy, no peer-dependency warnings.
   With decision 4, `npm run types:check` over the copied components becomes the real
   proof, and `npm run build` stays as a smoke check.

4. **CQR-197 is folded into this cycle.** The components get copied on this branch and
   ship in the same PR as the packages, which closes both tickets. The concern about
   unused packages on `master` goes away.

5. **The canonical `.specs/` docs are seeded in this cycle.** `README.md`, `product.md`,
   `architecture.md`, `roadmap.md` and `features/admin-ui/README.md`, written during
   refinement as the intended state and brought to as-built at the end of the build.

6. **No `scenarios.feature` for this cycle.** Packages and copied components change
   nothing a user can see. Business-level scenarios start with CQR-201, sign in.

## Spec deltas

None to the canonical docs, since there are none yet (question 5). `package.json` and
`package-lock.json` are the only state that changes.

## Vocabulary

"Catalyst" is the Tailwind Plus UI kit, sold apart from its templates. "The kit" is the
ZIP's `typescript/` folder. "The demo app" is the Next.js app in the ZIP's `demo/` folder,
which this project doesn't use.
