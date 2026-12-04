# Request: Route Catalyst links through Inertia

|                  |                                                                                                                                                                                                                                  |
|------------------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-198](https://linear.app/cqr/issue/CQR-198/route-catalyst-links-through-inertia), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 3 of 7 in the [Catalyst integration plan](https://claude.ai/artifact/FRkUkSYTw1faLVqmVawSME). Created 2026-12-04. |
| **Branch**       | `feat/route-catalyst-links-through-inertia`, cut from `main` at `c2ced8f` (`docs(CQR-196): record that the cycle branch became main`).                                                                                            |
| **User framing** | "Start a cycle for CQR-198 with a request.md." The ticket: make every Catalyst link navigate with Inertia instead of reloading the page.                                                                                          |
| **Type**         | Feature plumbing. One kit file, no page or route.                                                                                                                                                                                |
| **Size**         | Trivial. The ticket estimates 15 minutes.                                                                                                                                                                                        |
| **Blocked by**   | [CQR-197](https://linear.app/cqr/issue/CQR-197), copy the components. Done on `main`.                                                                                                                                           |
| **Blocks**       | [CQR-200](https://linear.app/cqr/issue/CQR-200), the sidebar shell, and [CQR-201](https://linear.app/cqr/issue/CQR-201), sign in and sign out.                                                                                  |
| **Refined**      | Not yet. The questions are at the end of this file.                                                                                                                                                                              |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

Catalyst renders every link through one file, `resources/js/components/catalyst/link.tsx`.
It ships as a plain `<a>` inside Headless UI's `DataInteractive`, with a TODO to plug in
the app's router link. As shipped, a click on any Catalyst link is a full page load: the
browser throws away the React tree, fetches the HTML again and boots the Inertia app from
scratch. The admin needs Inertia visits instead, so the sidebar shell in CQR-200 keeps its
state between pages and Inertia's progress bar runs.

## Requested change

From the ticket: swap in Inertia's `Link`, and keep the `DataInteractive` wrapper so hover
and focus styles still apply.

```tsx
import * as Headless from '@headlessui/react'
import { Link as InertiaLink } from '@inertiajs/react'
import React, { forwardRef } from 'react'

export const Link = forwardRef(function Link(
  props: { href: string } & React.ComponentPropsWithoutRef<'a'>,
  ref: React.ForwardedRef<HTMLAnchorElement>
) {
  return (
    <Headless.DataInteractive>
      <InertiaLink {...props} ref={ref} />
    </Headless.DataInteractive>
  )
})
```

"If Inertia's prop types clash with the anchor props, narrow the props type instead of
casting."

## What the kit, Inertia and the app show

Checked on 2026-12-04 against this repo at `c2ced8f`, the installed `@inertiajs/react`
3.8.0, and the Catalyst docs at `catalyst.tailwindui.com/docs`.

**Eight kit components render through `Link`.** Seven of them derive their link props from
`typeof Link`, so the props type in `link.tsx` becomes the prop type of every Catalyst link.

| Component      | When it renders `Link`                                           | Props derived from `typeof Link` |
|----------------|------------------------------------------------------------------|----------------------------------|
| `button.tsx`   | `Button` with an `href`                                          | yes                              |
| `badge.tsx`    | `BadgeButton` with an `href`                                     | yes                              |
| `avatar.tsx`   | `AvatarButton` with an `href`                                    | yes                              |
| `text.tsx`     | `TextLink`, always                                               | yes                              |
| `navbar.tsx`   | `NavbarItem` with an `href`                                      | yes                              |
| `sidebar.tsx`  | `SidebarItem` with an `href`, as `Headless.CloseButton as={Link}` | yes, through `Headless.ButtonProps` |
| `dropdown.tsx` | `DropdownItem` with an `href`, as `Headless.MenuItem as={Link}`  | yes, through `Headless.MenuItemProps` |
| `table.tsx`    | `TableCell` in a `TableRow` with an `href`, as a full-cell overlay | no, the row takes `href`, `target` and `title` |

**The Catalyst docs and the ticket disagree on the props type.** The docs' "Integrating
with Inertia.js" example types the props as Inertia's `InertiaLinkProps`. The ticket keeps
the kit's `{ href: string } & React.ComponentPropsWithoutRef<'a'>`. With `InertiaLinkProps`,
every Catalyst link also accepts Inertia's visit options, such as `method`, `data`,
`preserveScroll`, `prefetch` and `only`, and `href` widens to `string | UrlMethodPair`.

**What Inertia 3.8's `Link` does,** read from `@inertiajs/react/dist/index.js` and
`@inertiajs/core`:

- It is a `forwardRef` component and spreads unknown props onto the element it renders, so
  the data attributes and handlers from `DataInteractive` reach the DOM.
- It leaves these clicks to the browser: Ctrl, Cmd, Shift or Alt held, any button but the
  left one, and links whose `target` is set to anything but `_self`. Opening a link in a new
  tab keeps working.
- It doesn't look at the URL. A plain click on an absolute URL to another site, a `mailto:`
  link or a link with `download` is still intercepted, and Inertia tries to visit it as an
  Inertia request.
- When `method` is anything but `get`, it renders `<button type="button">` instead of `<a>`.
  The forwarded ref is then a button, while the kit types it as `HTMLAnchorElement`.

**Nothing renders a Catalyst link yet.** The only pages are Welcome and Error, and neither
imports the kit. The repo has no frontend test runner: `package.json` has neither Vitest nor
Testing Library. So `npm run types:check` is the only check this cycle can run without
adding a page or a test setup. The ticket's behavior check, a sidebar click making an
Inertia visit, needs CQR-200's shell.

**Earlier decisions that bind this cycle,** from
[`features/admin-ui/README.md`](../../features/admin-ui/README.md):

- Kit files stay close to how they ship, and `link.tsx` is the one planned change.
- Every change to a kit file is recorded as an as-built delta in the cycle that makes it.
- Kit files pass `vp check` with `denyWarnings`, with no lint ignores.

## Scope as briefed

**In:**

- `resources/js/components/catalyst/link.tsx` renders Inertia's `Link` inside
  `DataInteractive`.
- The kit's TODO comment in `link.tsx`, which this change resolves, goes away.
- The `.specs/` docs that describe `link.tsx`: `features/admin-ui/README.md`,
  `architecture.md` and the status in `.specs/README.md`.

**Out:**

- Any other kit file.
- Pages, layouts and routes. Those are CQR-200 to CQR-202.
- The Inter font, CQR-199.
- `cargo` changes. No Rust file is touched.

## Acceptance criteria as briefed

From the ticket:

1. `link.tsx` renders Inertia's `Link`.
2. `npm run types:check` passes with no type casts.
3. Once the app shell exists, clicking a sidebar link makes an Inertia visit, not a full
   page load.

The repo's own gates also apply: `npm run check` and `npm run build` pass.

## Questions to settle before the spec

One round, as `refine-request` asks.

1. **Which props type?** The kit's `{ href: string } & React.ComponentPropsWithoutRef<'a'>`,
   as the ticket sketches, or `InertiaLinkProps`, as the Catalyst docs show? The wider type
   lets any Catalyst link carry `method`, `preserveScroll` or `prefetch`. CQR-200's Sign out
   item could then post to `/logout` as a `DropdownItem`. It also means a non-GET link
   renders as a `<button>`, behind a ref typed as an anchor. The narrow type keeps the kit's
   surface and leaves non-GET actions to `<Form>` or `router`.
2. **Links that aren't Inertia pages.** Should `link.tsx` render a plain `<a>` for external
   URLs, `mailto:` and `tel:` links and links with `download`? Or is a Catalyst link
   internal-only by rule, with anything else written as a plain `<a>`?
3. **How to prove it in this cycle.** The type check is the only check available today.
   Options: leave the click behavior to CQR-200, as ticketed. Add Vitest and Testing
   Library now, with tests for `link.tsx`. Or add a throwaway page that renders a few links
   for a manual check.
4. **Fold CQR-199 in?** Switching to Inter takes 15 minutes, touches three other files and
   doesn't depend on this change. One branch for both tickets, or keep them apart?

## Spec deltas

Intended, pending the answers above:

- `features/admin-ui/README.md`: "Links go through Inertia" moves from intended to
  implemented, with the props type that was chosen.
- `architecture.md`: the frontend structure stops calling `link.tsx` a plain `<a>`. If
  question 3 adds a test runner, the quality gates table gains it.
- `.specs/README.md`: the current status lists CQR-198 as done.

## Vocabulary

"A Catalyst link" is any kit component that renders through `link.tsx`. "An Inertia visit"
is a client-side navigation by Inertia's router: a request with the `X-Inertia` header,
answered with page JSON, with no full page load.
