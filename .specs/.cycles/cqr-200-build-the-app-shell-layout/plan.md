# Plan: The app shell and the dashboard

CQR-200, with CQR-202 folded in. Refined 2026-12-04. The decisions are at the end of
[`request.md`](./request.md), and the acceptance scenarios are in
[`scenarios.feature`](./scenarios.feature).

**Size:** small to medium, about 2 hours: the ticket's hour, CQR-202's 45 minutes, and
history encryption. The first page behind auth, and the first runtime use of `motion`.

## What changes

The delta from the current state in [`architecture.md`](../../architecture.md) and
[`features/admin-ui/README.md`](../../features/admin-ui/README.md):

| Area                        | Today                                              | After this cycle                                                                 |
|-----------------------------|----------------------------------------------------|----------------------------------------------------------------------------------|
| Routes, `src/routes/web.rs` | `/` renders Welcome                                | `/` redirects to `/dashboard`, and `GET /dashboard` renders the dashboard. Both behind `Authenticate` |
| Handlers                    | `session`, `welcome`                               | `session`, `dashboard`. `welcome` is gone                                        |
| Home page                   | None, so `/` is the fallback                       | `dashboard::show`, marked `#[laravel::auth::page(home)]`                          |
| Sign-in fallback            | `welcome::show`                                    | `dashboard::show`                                                                |
| Inertia history             | Plain                                              | Encrypted on every page, cleared on sign out                                     |
| Frontend                    | `layouts/auth-layout.tsx`, pages `Auth/Login`, `Welcome`, `Error` | Plus `layouts/app-layout.tsx` and `pages/Dashboard.tsx`. `Welcome` and `resources/js/welcome/` are gone |
| Packages                    | `vgpu`, `@vgpu/wgsl`, and the WGSL Vite plugin     | Removed                                                                          |
| `.env.example`              | `APP_NAME=Laravel`                                 | `APP_NAME="RS Feature Flags"`                                                    |
| Feature tests               | 20, in `auth.rs`, `welcome.rs` and `api.rs`        | `welcome.rs` replaced by `dashboard.rs`. `auth.rs` follows the new home page     |

## Approach

### 1. The app layout

**`resources/js/layouts/app-layout.tsx`**, default export `AppLayout`, the way
`auth-layout.tsx` exports `AuthLayout`. It is the demo's `ApplicationLayout`, trimmed:

```tsx
const navigation = [
    { name: 'Dashboard', href: '/dashboard', icon: HomeIcon },
    { name: 'Flags', href: '/flags', icon: FlagIcon },
    { name: 'Environments', href: '/environments', icon: Square3Stack3DIcon },
    { name: 'SDK connections', href: '/sdk-connections', icon: CodeBracketSquareIcon },
    { name: 'API keys', href: '/api-keys', icon: KeyIcon },
];

function isCurrent(url: string, href: string) {
    const path = url.split('?')[0];
    return path === href || path.startsWith(`${href}/`);
}
```

- **`SidebarLayout`** from the kit, with a `sidebar` and a mobile `navbar`.
- **`SidebarHeader`:** a `SidebarItem` linking to `/dashboard`, with `FlagIcon` and the
  shared `name` (decision 4). Not marked current.
- **`SidebarBody`:** one `SidebarSection` with the five items from `navigation`,
  `current={isCurrent(url, item.href)}`, where `url` comes from `usePage()`.
- **`SidebarFooter`,** hidden below `lg` as in the demo: a `Dropdown` whose button is a
  `SidebarItem` showing an `Avatar` with the admin's initials, their name and email, and
  `ChevronUpIcon`. It opens `AccountMenu` anchored `top start`.
- **Mobile `Navbar`:** `NavbarSpacer`, then a `Dropdown` whose button is a `NavbarItem`
  with the initials `Avatar`, opening `AccountMenu` anchored `bottom end`.
- **`AccountMenu`:** one `DropdownItem href="/logout" method="post"` with
  `ArrowRightStartOnRectangleIcon` and "Sign out" (decision 5). Inertia renders a
  non-GET link as a `<button>`.
- **Initials:** the first letter of the first two words of `auth.user.name`, upper case.
  "Test User" gives "TU".
- `auth.user` is typed `User | null`. The layout only wraps pages behind `Authenticate`,
  so it reads `auth.user` with a non-null guard: when it is `null`, it renders the
  shell without the user menu rather than throwing.

Pages attach it the way `Login` attaches its layout: `Dashboard.layout = AppLayout`.
Every page that uses the same component keeps one mounted layout across visits, so the
sidebar's state and the `motion` indicator survive navigation.

### 2. The dashboard behind auth

**`src/http/handlers/dashboard.rs`:**

```rust
#[laravel::auth::page(home)]
pub async fn show() -> Page {
    inertia::render("Dashboard", ())
}
```

**Routes,** in `src/routes/web.rs`. `/` and `/dashboard` join the existing
`Authenticate` group, and `welcome` leaves:

```rust
route.middleware(Authenticate).group(|route| {
    route.get("/", async || redirect!(dashboard::show));
    route.get("/dashboard", dashboard::show);
    route.post("/logout", session::destroy);
});
```

- A guest at `/` or `/dashboard` hits `Authenticate`, which sends them to the page marked
  `login`. It stores the path they wanted, so `Redirect::intended` brings them back
  after they sign in.
- `RedirectIfAuthenticated` now sends a signed-in visit to `/login` to the page marked
  `home`, `/dashboard`.
- In `session::store`, the fallback becomes `Redirect::intended(dashboard::show, ())`.
- If `redirect!` doesn't take a handler path inside a route closure, use
  `Redirect::to("/dashboard")`.

**`resources/js/pages/Dashboard.tsx`** (decision 9):

- `<Head title="Dashboard" />`, then `Heading` "Dashboard".
- An empty state under it: `Subheading` "No flags yet", `Text` "Flags you create will
  show up here.", and `<Button href="/flags">Go to flags</Button>`. The button 404s until
  feature 1 (decision 2).
- `Dashboard.layout = AppLayout`.

### 3. Remove the Welcome page and `vgpu`

- Delete `resources/js/pages/Welcome.tsx`, `resources/js/welcome/` and
  `src/http/handlers/welcome.rs`, and drop `welcome` from `handlers/mod.rs`.
- `npm uninstall vgpu @vgpu/wgsl`.
- Drop `wgslVitePlugin` and its import from `vite.config.ts`, and
  `"@vgpu/wgsl/wgsl-types"` from `tsconfig.json`'s `types`.
- `npm audit` should no longer report the 2 high findings from `vgpu`.

### 4. History encryption

Decision 3, from `inertia.md`'s "History encryption" and `authentication.md`'s
"Logging out":

```rust
impl inertia::Middleware for HandleInertiaRequests {
    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}
```

And in `session::destroy`, after `auth.logout()`, `inertia::clear_history()?`. The two
docs disagree on the call: `authentication.md` uses an `Inertia` extractor,
`inertia.md` the free function. The crate has both. Use the free function, so `destroy`
keeps its signature.

The page object carries `encryptHistory` and `clearHistory`. The test helper exposes
them as `assert_inertia().page().encrypt_history` and `.clear_history`.

### 5. Feature tests

**`tests/dashboard.rs`,** replacing `tests/welcome.rs`:

| Test                                        | Checks                                                              |
|---------------------------------------------|---------------------------------------------------------------------|
| A guest is sent from `/` to sign in         | `GET /` redirects to `/login`                                       |
| A guest is sent from the dashboard to sign in | `GET /dashboard` redirects to `/login`                            |
| Home goes to the dashboard                  | `GET /` with `acting_as` redirects to `/dashboard`                  |
| The dashboard renders                       | `GET /dashboard` with `acting_as` is `Dashboard`                    |
| Signing in after a guest visit returns there | A guest's `GET /dashboard`, then a sign-in with its cookies, redirects to `/dashboard` |
| Pages encrypt their history                 | The dashboard's page object has `encryptHistory` set                |
| Signing out clears the history              | After `POST /logout`, the `/login` page has `clearHistory` set      |

**`tests/auth.rs`:**

- The sign-in redirects that expect `/` expect `/dashboard`: `an_admin_can_sign_in`,
  `the_email_is_not_case_sensitive`, `remember_me_signs_the_admin_back_in_after_the_session_ends`,
  `a_signed_in_admin_skips_the_sign_in_page` and `the_seeded_admin_can_sign_in`.
- `pages_get_the_signed_in_admin` reads `/dashboard`, and `pages_get_no_user_for_a_guest`
  reads `/login`, since a guest's `/` is now a redirect.

### 6. Check it in a browser

On the dev server, with the seeded `test@example.com`:

- `/` as a guest lands on `/login`. Signing in lands on `/dashboard` inside the shell,
  with Dashboard marked current and the tab titled "Dashboard".
- The sidebar shows the app name, the five items, and the footer with "TU", "Test User"
  and `test@example.com`.
- The current-item bar renders. It is `motion` 15's `layoutId` indicator. With one real
  page, it can't move between items yet, so check that it draws and that the console has
  no errors. Moving between items waits for feature 1's Flags page.
- Clicking Flags shows the `Error` page (decision 2). Back returns to the dashboard.
- Sign out from the footer menu lands on `/login`. The back button doesn't show the
  dashboard.
- At 375 px, the top bar shows the menu button and the initials. The menu button opens
  the sidebar, and the initials open the Sign out menu.
- Light and dark mode at 1280 px and at 838 px, the width that caught CQR-201's dark-mode
  bug.
- After `npm run build`, `grep "is not an app URL" public/build/assets/*.js` finds
  nothing, now that the shell renders Catalyst links.

### 7. Bring `.specs/` to as-built

Mark the intended items from this refinement as implemented, record deviations as
as-built notes below, and update the cycles index, `roadmap.md` and `.specs/README.md`.

### 8. Leave it open for the user

After the gates, start the dev server again and leave the built-in browser on the
dashboard, signed in as `test@example.com`, for the user's own check.

## Out of scope

- Pages for features 1 to 6. Their nav items 404 (decision 2).
- The team switcher, which returns with projects in v2.
- Any dashboard content beyond the empty state.
- My account, Privacy policy and Share feedback (decision 5).
- A user picture or upload.

## Risks

- **`motion` 15 at runtime.** The kit was tested with 12.x. If the indicator throws or
  misdraws, `npm install motion@^12` is the fallback from CQR-196. With one real page,
  the move between items can't be seen in this cycle.
- **History encryption needs Web Crypto,** so HTTPS or `localhost`. The dev server is on
  `localhost`. A plain-HTTP deployment on another host would break page loads. Recorded
  for deployment.
- **`clear_history` on a redirect.** `POST /logout` returns a redirect, and the flag has
  to reach the next page. The "Signing out clears the history" test proves it does.
- **Persistent layouts and the Error page.** A click on a 404 nav item swaps the whole
  page, layout included, for `Error`. That is accepted (decision 2), but Back must
  restore the dashboard cleanly.
- **The sketches are from the docs, not compiled.** `redirect!` in a route closure and
  `inertia::Config` in `configure` are the ones to watch. Follow the compiler and record
  changes as as-built notes.

## Delivery

- Branch `feat/build-the-app-shell-layout`, after the `cycle` commit `26adf8a`.
- One commit per task, `feat(CQR-200): …` or `feat(CQR-202): …` by the ticket the task
  belongs to, and `docs(CQR-200): …` for specs, each with its `tasks.md` checkbox.
- The repo has no git remote, so there is no PR. Merging into `main` is the user's call
  when the tasks are done.

## As-built notes

1. **`resources/images/` went with Welcome.** The starter's `laravel.svg` and
   `sky.webp` were imported by `Welcome.tsx` only, so task 3 removed them too. Nothing
   else in `resources/`, `src/` or the views referenced them.

2. **`motion` 15 draws the indicator, but its move is still unchecked.** In the browser,
   the current-item bar sits beside Dashboard, 20 px tall, and the console has no
   errors. Dashboard is the only real page, so the bar has nowhere to move to. Watching
   it slide between items waits for the first feature page, Flags. The `motion@^12`
   fallback from CQR-196 stays on the table until then.

3. **Back after signing out lands on `/login`, not on a blank page.** Pressing Back
   after Sign out briefly shows the `/dashboard` URL, then Inertia can't decrypt the
   stored page, reloads it from the server, and `Authenticate` sends the guest to
   `/login`. The dashboard's content never shows.

4. **The `Error` page is light only.** The starter's `Error.tsx` paints its own white
   background, so a 404 from the nav (decision 2) shows a white page in dark mode, and
   it has no link back. Accepted for now, since every 404 nav item goes away as its
   feature ships. Recorded as a known gap in `architecture.md`.

5. **Merged by fast-forward.** The user approved the merge on 2026-12-05, after their
   own check in the browser. `main` had not moved since the branch was cut at
   `585449c`, so it fast-forwarded to `7358d2b` with no merge commit. All seven gates
   passed on `d4d6fd7`, and the commits after it change `.specs/` only. The branch
   `feat/build-the-app-shell-layout` still exists and points at the same commit.
