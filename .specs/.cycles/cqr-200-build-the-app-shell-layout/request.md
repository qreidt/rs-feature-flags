# Request: Build the app shell layout with the Catalyst sidebar

|                  |                                                                                                                                                                                                                                                       |
|------------------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-200](https://linear.app/cqr/issue/CQR-200/build-the-app-shell-layout-with-the-catalyst-sidebar), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 5 of 7 in the [Catalyst integration plan](https://claude.ai/artifact/FRkUkSYTw1faLVqmVawSME). Created 2026-12-04. |
| **Branch**       | `feat/build-the-app-shell-layout`, cut from `main` at `585449c` (`docs(CQR-201): mark the cycle merged and closed`).                                                                                                                                  |
| **User framing** | "Start cycle CQR-200. Write a request.md, plan.md and tasks.md. At the end of the implementation I want to see it ready in your browser panel to finish validation." The ticket: a shared layout that every signed-in admin page renders inside.      |
| **Type**         | Feature. A layout component, as briefed. No routes.                                                                                                                                                                                                   |
| **Size**         | Small. The ticket estimates 1 hour.                                                                                                                                                                                                                   |
| **Blocked by**   | [CQR-198](https://linear.app/cqr/issue/CQR-198), Catalyst links through Inertia. Done on `main`.                                                                                                                                                      |
| **Blocks**       | [CQR-202](https://linear.app/cqr/issue/CQR-202), the dashboard behind auth.                                                                                                                                                                           |
| **Related**      | [CQR-201](https://linear.app/cqr/issue/CQR-201), done: the `POST /logout` route and the shared `auth.user` this layout uses. [CQR-196](https://linear.app/cqr/issue/CQR-196), done: `motion` 15, first rendered here.                                  |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

Every admin screen needs the same frame: navigation, who is signed in, and a way to sign
out. Nothing provides it yet. The sign-in page is the only Catalyst page, and after
signing in an admin lands on the starter's Welcome page, which has no navigation and no
Sign out. CQR-201 left the Sign out button to this ticket (its decision 6).

## Requested change

From the ticket. Port the kit demo's `application-layout.tsx` (in
`demo/typescript/src/app/(app)/`) into `resources/js/layouts/app-layout.tsx`:

- Use Catalyst's `SidebarLayout`, with the nav items Dashboard, Flags, Environments, SDK
  connections and API keys.
- Replace Next's `usePathname()` with Inertia's `usePage().url` to mark the current item.
- Drop the demo's team switcher. Projects (roadmap feature 7) bring it back in v2.
- Keep the user dropdown, with a Sign out item that posts to `/logout`.
- Attach the layout as an Inertia persistent layout, so the sidebar doesn't remount on
  every visit.

The ticket notes that the routes for Flags, Environments, SDK connections and API keys
don't exist yet, and that those links return 404 until their features land.

## Notes left on the ticket by earlier cycles

- **CQR-196:** `motion` is at 15.x, three majors past the 12.x the kit was tested with.
  Check that the sidebar's current-item indicator moves smoothly between items. If it
  misbehaves, fall back with `npm install motion@^12`.
- **CQR-198:** Sign out can be `<DropdownItem href="/logout" method="post">`, and Inertia
  renders a non-GET link as a `<button>`. Catalyst links take app URLs only. Check that
  the production bundle has no "is not an app URL" string. CQR-201 has since done that
  check.
- **CQR-201:** the user menu reads the shared prop `auth.user`, `{ id, name, email }`,
  typed globally, so `usePage()` needs no generic. `POST /logout` redirects to `/login`.
  The browser check of signing out happens in this ticket.

## What the kit and the app show

Checked on 2026-12-04 against this repo at `585449c`, the kit's demo, and the installed
`laravel-rust` 0.2.0 docs (`authentication.md`, `inertia.md`).

**The kit's `SidebarLayout`** takes `navbar` and `sidebar` props. From `lg` (1024 px) up,
the sidebar is fixed at 16 rem on the left. Below that, a top bar with a menu button
opens the same sidebar as a slide-out dialog. The page content sits in a white card,
centered at `max-w-6xl`.

**The demo's `ApplicationLayout`** has a team switcher in the sidebar header, four nav
items (Home, Events, Orders, Settings), an "Upcoming Events" section, Support and
Changelog links, and a footer dropdown with a photo, a name and an email. That dropdown
opens My account, Privacy policy, Share feedback and Sign out. On mobile, the top bar
repeats the same menu behind the avatar. The demo's Sign out is a plain link to
`/login`, and it reads the path with Next's `usePathname()`.

**`SidebarItem`** draws the current-item bar as a `motion.span` with
`layoutId="current-indicator"`, inside one `LayoutGroup` per `SidebarSection`. It is the
only `motion` code the shell uses, and the first that runs `motion` 15.

**Inertia.** `usePage().url` is the path plus the query string. The sign-in page attaches
its layout as `Login.layout = AuthLayout`. A layout attached that way persists across
visits between pages that use the same layout component.

**The app.**

- Shared props: `name` from `APP_NAME` ("RS Feature Flags" in the local `.env`,
  "Laravel" in `.env.example`), `status` and `auth.user`.
- `User` has no picture, so the demo's photo avatars have nothing to show.
- After signing in, `Redirect::intended` falls back to `welcome::show` at `/`.
- **No route renders a page that could use the shell.** `/` is the public Welcome page,
  full screen with its own design, and `/login` uses the auth layout. `/dashboard` and the
  four feature routes don't exist. Unknown paths hit the fallback, which answers 404 with
  the Inertia `Error` page, outside any layout.

**History.** The framework docs pair signing out with Inertia history encryption:
`encrypt_history(true)` in the Inertia middleware, and `inertia::clear_history()` on
logout, so the back button can't restore admin pages. CQR-201 left it for when pages sit
behind auth (its decision 5).

## Scope as briefed

**In:**

- `resources/js/layouts/app-layout.tsx`, ported from the demo.
- The five nav items, with the current one marked from `usePage().url`.
- The user dropdown with Sign out, posting to `/logout`.
- Attached as a persistent layout. The mobile menu below `lg`.

**Out:**

- The team switcher. It returns with projects in v2.
- Routes and pages for features 1 to 6.
- The dashboard, `/` redirects and removing Welcome (CQR-202).

## Acceptance criteria as briefed

From the ticket:

1. The sidebar lists Dashboard, Flags, Environments, SDK connections and API keys.
2. The current page's item is highlighted, based on `usePage().url`.
3. Pages attach it as a persistent layout.
4. At phone width the sidebar collapses into Catalyst's mobile menu.
5. `npm run types:check`, `npm run check` and `npm run build` pass.

The repo's other gates also apply: `npm test`, `cargo test`, `cargo clippy --all-targets`
and `cargo fmt --check`. The user adds a sixth: the shell is open in the built-in browser
at the end, ready for their own check.

## Questions to settle before the spec

One round, as `refine-request` asks.

1. **Which page shows the shell?** As briefed, no route renders a page inside it, so
   there is nothing to see in the browser. Fold CQR-202 into this cycle (dashboard,
   `/` redirects, Welcome and `vgpu` removed), add a bare `/dashboard` only and leave the
   rest to CQR-202, or add a development-only preview page?
2. **Nav items with no page yet.** Flags, Environments, SDK connections and API keys
   have no routes. Keep them as links that 404, as the ticket says, show them disabled
   and marked "Soon", or hide them until each feature lands?
3. **History encryption.** Once a page sits behind auth, turn it on, with
   `clear_history` on sign out, or keep it as a known gap?
