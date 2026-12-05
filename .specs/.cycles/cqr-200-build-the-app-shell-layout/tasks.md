# Tasks: The app shell and the dashboard

CQR-200, with CQR-202 folded in. See [`plan.md`](./plan.md) and
[`scenarios.feature`](./scenarios.feature). Markers: `[ ]` to do, `[-]` in progress,
`[x]` done.

Branch: `feat/build-the-app-shell-layout`. One commit per task, with its checkbox update
in the same commit.

- [x] **1. Build the app shell layout**
  - Move CQR-200 and CQR-202 to In Progress in Linear when this task starts.
  - Add `resources/js/layouts/app-layout.tsx`, per `plan.md` approach 1: the header with
    the app name, the five nav items with `isCurrent`, the footer menu and the mobile top
    bar, both opening Sign out.
  - Set `APP_NAME="RS Feature Flags"` in `.env.example` (decision 4).
  - Done when: `npm run types:check`, `npm run check` and `npm run build` pass. No page
    uses the layout yet.
  - Commit: `feat(CQR-200): add the app shell layout`.
  - Result, 2026-12-04: CQR-200 and CQR-202 moved to In Progress. The layout compiled
    as sketched: `DropdownButton as={SidebarItem}` and `as={NavbarItem}` type-check, and
    Heroicons' icons carry `data-slot="icon"`, so the kit styles them. The initials
    avatar is zinc 900 on white, inverted in dark mode. `types:check`, `check` and
    `build` pass. The build has no layout chunk yet, since no page imports it.

- [x] **2. Add the dashboard behind auth**
  - Add `src/http/handlers/dashboard.rs` with `show`, marked
    `#[laravel::auth::page(home)]`, and register it.
  - In `web.rs`, put `GET /` (a redirect to the dashboard) and `GET /dashboard` in the
    `Authenticate` group, and drop the Welcome route.
  - Change the sign-in fallback in `session::store` to `dashboard::show`.
  - Add `resources/js/pages/Dashboard.tsx` with its empty state, attached to
    `AppLayout`, per approach 2.
  - Replace `tests/welcome.rs` with `tests/dashboard.rs`: the redirect and render rows of
    approach 5. Move `tests/auth.rs` to the new home page.
  - Done when: `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`,
    `npm run types:check`, `npm run check` and `npm run build` pass.
  - Commit: `feat(CQR-202): add the dashboard behind auth`.
  - Result, 2026-12-04: the sketches compiled as written, `redirect!(dashboard::show)`
    inside the route closure included. The empty state also shows a 24 px outline flag
    icon above "No flags yet". `tests/dashboard.rs` has 5 tests: both guest redirects,
    home to the dashboard, the render, and a guest's `/` coming back to `/` after
    signing in, which proves `Redirect::intended`. With `/dashboard` as the target, the
    intended URL and the fallback are the same, so the test uses `/`. In `tests/auth.rs`,
    five sign-in redirects now expect `/dashboard`, and the two shared-user tests read
    `/dashboard` and `/login`. `cargo test` passes 24, and `clippy`, `fmt --check`,
    `types:check`, `check` and `build` are clean. The `Dashboard` chunk is 146 kB, 50 kB
    gzipped, the first to carry `motion`.

- [x] **3. Remove the Welcome page and `vgpu`**
  - Delete `pages/Welcome.tsx`, `resources/js/welcome/` and the `welcome` handler.
  - `npm uninstall vgpu @vgpu/wgsl`, and drop the WGSL plugin from `vite.config.ts` and
    its types from `tsconfig.json`, per approach 3.
  - Done when: `npm run types:check`, `npm run check`, `npm run build`, `cargo test` and
    `cargo clippy --all-targets` pass, and `npm audit` no longer lists `vgpu`.
  - Commit: `chore(CQR-202): remove the Welcome page and vgpu`.
  - Result, 2026-12-04: also removed `resources/images/`, the starter's `laravel.svg`
    and `sky.webp`, which only Welcome imported (as-built note 1). `npm uninstall`
    dropped 156 lines from the lockfile, and `npm audit` reports 0 vulnerabilities, down
    from 2 high. With Welcome gone, Vite splits the kit into shared chunks: `Login` drops
    from 50 kB to 16 kB, and `Dashboard` stays at 146 kB. `types:check`, `check`,
    `build`, `clippy` and `cargo test`, 24 tests, pass.

- [x] **4. Encrypt history and clear it on sign out**
  - Add `configure` with `encrypt_history(true)` to `HandleInertiaRequests`, and
    `inertia::clear_history()` to `session::destroy`, per approach 4.
  - Add the two history rows of approach 5 to `tests/dashboard.rs`.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-200): encrypt history and clear it on sign out`.
  - Result, 2026-12-04: both sketches compiled as written, `inertia::Config` in
    `configure` and the free function `inertia::clear_history()?` in `destroy`. The
    clear flag survives the redirect: the `/login` page after `POST /logout` has
    `clearHistory` set, and a plain `/login` visit before signing out doesn't. `cargo
    test` passes 26, 7 of them in `tests/dashboard.rs`. `clippy` and `fmt --check` are
    clean.

- [x] **5. Check it in a browser**
  - Run the dev server and walk through approach 6: guest redirects, sign in to the
    dashboard, the sidebar and footer, the `motion` indicator, a 404 nav item, sign out
    and the back button, 375 px, light and dark at 1280 and 838 px, and the bundle grep.
  - Record anything that differs from the plan as an as-built note in `plan.md`.
  - Done when: every check in approach 6 holds, or the failure is fixed or recorded.
  - Commit: `docs(CQR-200): record the browser check`, only if this task changed a file.
  - Result, 2026-12-05, in the built-in browser on `http://localhost:8000`, as
    `test@example.com`: a guest's `/` and `/dashboard` land on `/login`. Signing in after
    the `/dashboard` visit lands on `/dashboard`, tab titled "Dashboard", with Dashboard
    marked current. The sidebar has "RS Feature Flags", the five items with the right
    URLs, and the footer with "TU", "Test User" and `test@example.com`. `motion` 15 draws
    the current-item bar beside Dashboard with no console errors (as-built note 2).
    Flags shows the 404 `Error` page, and Back restores the dashboard. The footer menu's
    Sign out lands on `/login`, and Back then can't show the dashboard (as-built note 3).
    At 375 px the top bar has the menu button and "TU": the button opens the sidebar
    with Dashboard marked, and "TU" opens Sign out. Light mode at 1280 px and both modes
    at 838 px read cleanly. The production bundle has no "is not an app URL" string. The
    `Error` page stays white in dark mode (as-built note 4).

- [x] **6. Run every gate**
  - `npm run types:check`, `npm run check`, `npm test`, `npm run build`, `cargo test`,
    `cargo clippy --all-targets` and `cargo fmt --check`.
  - Stop the dev server first, so `cargo` can rebuild the binary on Windows.
  - Done when: all pass, or a gate that can't run locally is recorded in `plan.md` with
    the reason.
  - Commit: `chore(CQR-200): run the quality gates`, only if this task changed a file.
  - Result, 2026-12-05, with the dev server stopped: all seven pass. `types:check`
    clean. `check`: 45 files formatted, no warnings in 37. `npm test`: 15 of 15.
    `build`: done. `fmt --check` and `clippy --all-targets` clean. `cargo test`: 26, that
    is 18 in `tests/auth.rs`, 7 in `tests/dashboard.rs` and `/api/version`.

- [x] **7. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`: the shell, the dashboard, the `/` redirect, the home page and
    history encryption move to implemented. Welcome and `vgpu` leave. Update the test
    count and the known gaps.
  - `features/admin-ui/README.md`: mark the shell and the dashboard implemented.
  - `roadmap.md`: mark CQR-200 and CQR-202 done.
  - `.specs/README.md`: refresh the current status and the build status.
  - `.cycles/README.md`: set this cycle's status to implemented, with a short summary.
  - `plan.md`: record each as-built delta.
  - Commit: `docs(CQR-200): record the as-built shell and dashboard`.
  - Result, 2026-12-05: all six updated, marked implemented but not merged.
    `architecture.md` drops four known gaps (`vgpu`'s audit findings, no page behind
    auth, no history encryption, `APP_NAME`) and the Welcome placeholder, and gains
    three: history encryption needs HTTPS or `localhost`, the 404 nav items land on a
    light-only `Error` page, and `motion` 15's move is unchecked. The roadmap's `motion`
    risk now names feature 1's Flags page as the check. `plan.md` holds as-built notes
    1 to 4.

- [x] **8. Update Linear**
  - Comment on CQR-200 and CQR-202 with the decisions that changed them: CQR-202 folded
    in, nav items 404, history encryption on, Sign out only in the menu.
  - Move CQR-200 and CQR-202 to Done when the branch merges.
  - Result, 2026-12-05: both moved to In Progress when task 1 started. Both comments are
    posted. The CQR-200 comment also records the half-done `motion` check, and the
    CQR-202 one lists what was removed. Moving both to Done waits for the merge into
    `main`, so this task stays in progress.
  - Merged 2026-12-05: `main` fast-forwarded to `7358d2b`, and CQR-200 and CQR-202
    moved to Done the same day, each with a comment.

- [x] **9. Hand off in the browser**
  - The repo has no git remote, so there is no PR. Report the branch, the commits and the
    as-built notes, and leave the merge into `main` to the user.
  - Start the dev server again and leave the built-in browser on the dashboard, signed in
    as `test@example.com`, for the user's check.
  - Result, 2026-12-05: handed off on `feat/build-the-app-shell-layout`, 11 commits ahead
    of `main` with this one. Code changes: 21 files, 277 lines added and 486 removed,
    most of the removals from Welcome's terrain and the lockfile. The merge is the
    user's call. The dev server runs again, and the built-in browser is on
    `/dashboard`, signed in as `test@example.com`. The untracked `.claude/launch.json`
    stays out of the branch.
