# Plan: Inertia links and the Inter font

CQR-198, with CQR-199 folded in. Refined 2026-12-04. The decisions are at the end of
[`request.md`](./request.md).

**Size:** small. Two tickets, one branch, about an hour. The font is the only change a
user can see. No page renders a Catalyst link until CQR-200.

## What changes

The delta from the current state in [`architecture.md`](../../architecture.md) and
[`features/admin-ui/README.md`](../../features/admin-ui/README.md):

| Area                          | Today                                          | After this cycle                                                                 |
|-------------------------------|------------------------------------------------|----------------------------------------------------------------------------------|
| `catalyst/link.tsx`           | The kit's plain `<a>`, with a TODO             | Inertia's `Link` inside `DataInteractive`, props typed `InertiaLinkProps`, a development-only warning for non-app `href`s |
| `resources/js/lib/`           | Does not exist                                 | `app-href.ts`, the pure app-URL check, and `app-href.test.ts`                    |
| `package.json` scripts        | No test script                                 | `test` runs `vp test` once                                                       |
| Fonts (`app.html`, `app.css`) | Instrument Sans and Instrument Serif           | Inter from fonts.bunny.net, with `cv11`                                          |
| Progress bar (`app.tsx`)      | Laravel red, `#F53003`                         | Zinc 500, `#71717a`                                                              |
| Quality gates                 | `types:check`, `check`, `build`, `cargo test`  | Plus `npm test`                                                                  |

## Approach

### 1. Route `link.tsx` through Inertia (CQR-198)

Follow Catalyst's "Integrating with Inertia.js" example, in the repo's format:

```tsx
import * as Headless from '@headlessui/react';
import { Link as InertiaLink, type InertiaLinkProps } from '@inertiajs/react';
import React, { forwardRef } from 'react';

export const Link = forwardRef(function Link(props: InertiaLinkProps, ref: React.ForwardedRef<HTMLAnchorElement>) {
    return (
        <Headless.DataInteractive>
            <InertiaLink {...props} ref={ref} />
        </Headless.DataInteractive>
    );
});
```

Delete the kit's TODO comment, which this change resolves.

Seven kit components derive their link props from `typeof Link`, so the new type reaches
`Button`, `BadgeButton`, `AvatarButton`, `TextLink`, `NavbarItem`, `SidebarItem` and
`DropdownItem`. They intersect it with `{ href: string }`, so their `href` stays a string.
`TextLink` takes the props as they are, so its `href` becomes optional, since Inertia
marks every link prop optional. `TableRow` passes a string `href` and is unaffected.

The ticket forbids casts. If a component doesn't type-check against the new props, narrow
the props type in `link.tsx`, for example by omitting the clashing keys. Don't cast, and
don't touch the other kit file unless no narrowing works. In that case, stop and ask.

### 2. Add the app-URL check (CQR-198)

A new file, `resources/js/lib/app-href.ts`, exports one pure function:

```ts
export function isAppHref(href: string, origin: string): boolean;
```

An app URL is one that Inertia can visit on this app:

| `href`                                   | App URL | Why                                           |
|------------------------------------------|---------|-----------------------------------------------|
| `/flags`, `/`                            | yes     | Path on this origin                           |
| `?page=2`                                | yes     | Query on the current page. Catalyst's pagination uses these |
| `http://localhost:8000/flags`, with `origin` `http://localhost:8000` | yes | Same origin |
| `https://example.com/docs`               | no      | Another origin                                |
| `//example.com/docs`                     | no      | Protocol-relative, so another origin          |
| `mailto:a@b.c`, `tel:+1555`              | no      | Not HTTP                                      |
| `javascript:void(0)`                     | no      | Not HTTP                                      |
| `#section`                               | no      | A hash alone isn't a page visit               |
| `flags`, `../flags`                      | no      | Relative paths depend on the current URL. The admin builds every `href` from `/` |
| `''`                                     | no      | Inertia would visit the current page          |

The function takes `origin` as a parameter so it stays pure and runs under `vp test`
without a DOM. It parses with `new URL(href, origin)` only for absolute URLs, and compares
`url.origin`.

`app-href.test.ts` sits beside it and covers every row of the table above, with an
`it.each` table. It imports from `vite-plus/test`.

`resources/js/lib/` is a new folder. It holds code that isn't a component, a layout, a
page or a type, the same place Laravel's React starter kit puts `utils.ts`.

### 3. Warn in development (CQR-198)

`link.tsx` runs the check in a `useEffect`, only when `import.meta.env.DEV` is true:

- For a string `href`, or the `url` of a `UrlMethodPair`, that fails `isAppHref` against
  `window.location.origin`.
- For a link with a `download` prop.

The warning names the `href` and the fix, for example: `Catalyst Link: "https://example.com"
is not an app URL. Use a plain <a> for external, mailto:, tel: and download links.`

`useEffect` never runs during server rendering, so `build:ssr` is unaffected. Vite replaces
`import.meta.env.DEV` with `false` in production, so the effect body and the
`app-href.ts` import drop out of the bundle.

`link.tsx` imports the check with a relative path, `../../lib/app-href`, the way the kit's
files import each other.

### 4. Add the test script

```json
"test": "vp test run"
```

Check `vp test --help` first. If `vp test` already runs once and exits, use it without
`run`. If the Vite plugins in `vite.config.ts` get in the way of the test run, such as the
Laravel or WGSL plugins, give the tests their own minimal config rather than changing the
app's.

### 5. Switch to Inter (CQR-199)

- `resources/views/app.html`: replace the Instrument Sans and Instrument Serif stylesheet
  with `https://fonts.bunny.net/css?family=inter:400,500,600,700`. Keep the preconnect.
- `resources/css/app.css`: in `@theme`, set `--font-sans` to Inter with the current
  fallbacks, add `--font-sans--font-feature-settings: 'cv11'`, and remove `--font-serif`.
  No page uses `font-serif`.
- `resources/js/app.tsx`: set the progress bar color to `#71717a`, Tailwind's zinc 500.
  Catalyst's neutrals are zinc, and zinc 500 shows on both the light and the dark
  background. It's a one-value change if the user prefers another color.

Check in a browser that the lowercase `a` is single-storey, which is what `cv11` turns on.
fonts.bunny.net serves Google's build of Inter. If that build lacks `cv11`, load
`https://rsms.me/inter/inter.css` instead, as the kit's demo app does, and record it as an
as-built note.

### 6. Prove it

- `npm run types:check`: the new props type against all 27 kit components.
- `npm run check`: format and lint, `denyWarnings` included, over `link.tsx`,
  `app-href.ts` and the test.
- `npm test`: the app-URL table.
- `npm run build`: a smoke check. No page imports the kit yet, so the bundle can't show
  that the warning drops out of production. CQR-200 checks that once the shell imports
  `link.tsx`.
- `cargo test`: `app.html` is rendered by the Rust server, and the starter has a test
  for the Welcome page. If the local database isn't available, record that instead.

### 7. Bring `.specs/` to as-built

Mark Inertia links and Inter as implemented in `features/admin-ui/README.md` and
`architecture.md`, add `npm test` to the quality gates, and record every kit change as an
as-built note here.

## Out of scope

- Any kit file other than `link.tsx`.
- A fallback to a plain `<a>` for non-app URLs (decision 2).
- Component tests, jsdom and React Testing Library. Click behavior is checked in CQR-200.
- Pages, layouts, routes and auth (CQR-200 to CQR-202).
- `cargo` changes. No Rust file is touched.

## Risks

- **The wider props may not type-check in every kit component.** `InertiaLinkProps`
  carries `as`, Inertia's callbacks and `AllHTMLAttributes`, and Headless UI's
  `MenuItemProps<typeof Link>` and `ButtonProps<typeof Link>` are generic over them.
  Mitigation: narrow in `link.tsx`, never cast (approach 1).
- **A non-GET link's ref is a button.** Accepted in decision 1. Nothing in the kit reads
  the ref's element type at runtime.
- **The warning can be noisy.** Every render of a bad link would log it, so the effect
  depends on the `href` and `download` values and runs only when they change.
- **bunny.net's Inter may lack `cv11`.** Fallback in approach 5.
- **`vp test` and the app's Vite plugins.** The test run loads `vite.config.ts`. If a
  plugin needs the Laravel dev server or a WGSL file, the fix is a test-only config.

## Delivery

- Branch `feat/route-catalyst-links-through-inertia`, after the `cycle` commit `7dd41d3`.
- One commit per task, in the style `feat(CQR-198): …`, `feat(CQR-199): …` and
  `docs(CQR-198): …`, each with its `tasks.md` checkbox.
- The repo has no git remote, so there is no PR to open. Merging into `main` is the
  user's call when the tasks are done.

## As-built notes

1. **The warning hook is dev-only as a whole, not just its effect.** Approach 3 guarded
   the effect body with `import.meta.env.DEV`. That would still ship a no-op `useEffect`
   in every Catalyst link in production. Instead, `link.tsx` defines
   `useAppHrefWarning` as the real hook when `import.meta.env.DEV` is true and as an
   empty function otherwise, and calls it unconditionally, so the rules of hooks hold.
   In production the dev branch is dead code, and the `isAppHref` import goes with it.
   The bundle check stays with CQR-200, the first ticket that imports the kit.

2. **`link.tsx` differs from the shipped kit file in three ways,** recorded here per the
   admin UI rule on kit changes: it renders Inertia's `Link` with `InertiaLinkProps`
   (task 1), the kit's TODO comment is gone (task 1), and it calls the development
   warning hook (task 3).

3. **Inter comes from rsms.me, not fonts.bunny.net.** With bunny's stylesheet, Inter
   loaded and the body computed `font-feature-settings: "cv11"`, but the lowercase `a`
   stayed double-storey. Bunny serves a build of Inter without that character variant.
   With `https://rsms.me/inter/inter.css`, the source the kit's demo app uses, the same
   probe renders the single-storey `a`. Checked in the built-in browser on the running
   app, 2026-12-04.

4. **`--font-sans` starts with `InterVariable` alone.** rsms's stylesheet defines two
   families: `InterVariable`, one variable file for weights 100 to 900, and `Inter`,
   static files per weight. Listing `Inter` as a fallback made the browser download a
   static face it never used, so the stack is `InterVariable` followed by the system
   fallbacks. The kit's demo writes `Inter`, which loads one static file per weight.

5. **Tailwind reads the `.specs/` docs.** The built CSS has a `.font-serif` rule although
   no source uses it. Tailwind's automatic source detection scans the repo, and this
   cycle's notes mention `font-serif`. The rule falls back to Tailwind's default serif
   stack and is harmless. `@source not '../../.specs';` in `app.css` would stop docs from
   adding utilities. Not done here, since it's outside both tickets.

6. **Merged by fast-forward.** The user approved the merge on 2026-12-04. `main` had not
   moved since the branch was cut at `c2ced8f`, so `git merge --ff-only` moved it to
   `2b63584` with no merge commit. The branch `feat/route-catalyst-links-through-inertia`
   still exists and points at the same commit.
