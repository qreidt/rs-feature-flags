# Tasks: Sign in and sign out

CQR-201. See [`plan.md`](./plan.md) and [`scenarios.feature`](./scenarios.feature).
Markers: `[ ]` to do, `[-]` in progress, `[x]` done.

Branch: `feat/add-sign-in-and-sign-out`. One commit per task, with its checkbox update in
the same commit.

- [x] **1. Build the sign-in page**
  - Move CQR-201 to In Progress in Linear when this task starts.
  - Add `resources/js/layouts/auth-layout.tsx`, wrapping the kit's `AuthLayout`.
  - Add `resources/js/pages/Auth/Login.tsx`, ported from the kit demo, per `plan.md`
    approach 1: `<Head>`, Inertia's `<Form>`, email, password, Remember me, Sign in. No
    logo, no forgot-password link, no sign-up line.
  - Done when: `npm run types:check`, `npm run check` and `npm run build` pass. No route
    renders the page yet.
  - Commit: `feat(CQR-201): add the sign-in page`.
  - Result, 2026-12-04: CQR-201 moved to In Progress. The layout is attached as
    `Login.layout = AuthLayout`, which Inertia 3.8's `ReactComponent` type accepts.
    `<Form>` has `resetOnError`, so a failed attempt clears the password. Headless UI's
    checkbox posts `"on"` when checked, which task 2 checks against `remember: bool`.
    `types:check`, `check` and `build` pass. The build has a 50 kB `Login` chunk, the
    first that imports the kit. It holds no "is not an app URL" string, so the
    development warning from CQR-198 stays out of production, as CQR-200 was going to
    check.

- [x] **2. Sign in**
  - Add `src/http/handlers/session.rs` with the `Login` input, `create` marked
    `#[laravel::auth::page(login)]`, and `store`, per approach 2. Register the module.
  - Add the `RedirectIfAuthenticated` group with `GET /login` and `POST /login` to
    `web.rs`, before the fallback.
  - Check what the Remember me checkbox posts, and make `remember: bool` accept it (the
    checkbox risk in `plan.md`).
  - Add `tests/auth.rs` with the sign-in rows of approach 6: the page renders, an admin
    signs in, the email isn't case-sensitive, a wrong password and an unknown email are
    rejected, Remember me, a signed-in admin skips the page, the seeded admin signs in.
  - Done when: `cargo test` passes, and `cargo clippy --all-targets` and `cargo fmt
    --check` are clean.
  - Commit: `feat(CQR-201): sign admins in`.
  - Result, 2026-12-04: the sketch from `plan.md` compiled as written, with
    `Redirect::intended(welcome::show, ())`. The checkbox risk didn't happen: a JSON body
    with `"remember": "on"`, as Inertia's `<Form>` sends it, deserializes into
    `remember: bool`. `tests/auth.rs` has 10 tests. Beyond the plan's rows, two prove
    Remember me end to end: without it there is no `remember_web` cookie, and the
    `remember_web` cookie alone, with no session, signs the admin back in. `cargo test`
    passes 12 tests, and `clippy` and `fmt --check` are clean.

- [x] **3. Throttle failed sign-ins**
  - Wrap the attempt in `store` with `check`, `hit` and `clear`, and turn a lockout into
    an error on `email`, per approach 3.
  - Add the test: five failures, then the right password gets the "Too many sign-in
    attempts" error and stays a guest.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-201): throttle failed sign-ins`.
  - Result, 2026-12-04: `retry_after()` is an `ExactDuration` that dereferences to a
    `Duration`. The wait rounds up to whole seconds, the way the framework's own
    `Retry-After` header does, with "1 second" in the singular. Three tests: five failures
    lock the form even for the right password, the lock counts `ADMIN@example.com` as
    `admin@example.com`, and a successful sign-in resets the count. `cargo test` passes
    15, and `clippy` and `fmt --check` are clean.

- [x] **4. Sign out**
  - Add `destroy` to `session.rs` and the `Authenticate` group with `POST /logout`, per
    approach 4.
  - Add the tests: an admin signs out and lands on `/login` as a guest, and a guest who
    posts to `/logout` is sent to `/login`.
  - Done when: `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` pass.
  - Commit: `feat(CQR-201): sign admins out`.
  - Result, 2026-12-04: `redirect!(create)` works for the redirect to `/login`. Three
    tests: the two planned, plus one that signs in with Remember me, signs out, and then
    finds the old `remember_web` cookie no longer signs anyone in. `cargo test` passes
    18, and `clippy` and `fmt --check` are clean.

- [x] **5. Share the signed-in user**
  - Add `auth.user` to `HandleInertiaRequests::share`, with `id`, `name` and `email`
    only, per approach 5.
  - Add the shared props type in `resources/js/types/index.ts`.
  - Add the test: `GET /` as a signed-in admin has `auth.user.email` and no
    `auth.user.password`, and as a guest `auth.user` is `null`.
  - Done when: `cargo test`, `npm run types:check` and `npm run check` pass.
  - Commit: `feat(CQR-201): share the signed-in user with every page`.
  - Result, 2026-12-04: Inertia 3.8 has global page props typing, so
    `resources/js/types/index.ts` exports `User` and augments `@inertiajs/core`'s
    `InertiaConfig.sharedPageProps` with `name`, `status` and `auth.user`. Every
    `usePage().props` is typed with no generic. A throwaway probe confirmed it:
    `auth.user?.email` type-checked, and `auth.user?.password` failed as expected. The
    probe was deleted. Two tests: a signed-in page has the `id`, `name` and `email` and
    none of `password`, `remember_token` or `email_verified_at`, and a guest's
    `auth.user` is `null`. `cargo test` passes 20, `types:check`, `check`, `clippy` and
    `fmt --check` are clean.

- [x] **6. Check it in a browser**
  - Run the dev server, seed the database, and walk through approach 7: sign in as
    `test@example.com`, a wrong password, the lockout, the Remember me cookie, light and
    dark mode, and a phone-width window.
  - Record anything that differs from the plan as an as-built note in `plan.md`.
  - Done when: every check in approach 7 holds, or the failure is fixed or recorded.
  - Commit: `docs(CQR-201): record the browser check`, only if this task changed a file.
  - Result, 2026-12-04, in the built-in browser on `http://localhost:8000`: the local
    database `laravel` didn't exist, so `migrate --force` created it before `db:seed`.
    `/login` renders the trimmed Catalyst page, tab title "Sign in". A wrong password
    shows "These credentials do not match our records." under the email field, keeps
    the email and clears the password. Six wrong attempts on a throwaway email showed
    "Too many sign-in attempts. Try again in 4 seconds." (as-built note 1). Light mode
    and a 375 px phone width lay out cleanly, and the console has no errors. Signing in
    as `test@example.com` with Remember me checked landed on `/`, with `auth.user` set
    to id 1, "Test User", `test@example.com`. Opening `/login` afterwards redirected to
    `/`. The `remember_web` cookie is httpOnly and the pane's network log only lists the
    followed GETs, so the cookie itself is covered by the feature tests, not this check.
    Signing out in a browser waits for CQR-200 (decision 6).

- [x] **7. Run every gate**
  - `npm run types:check`, `npm run check`, `npm test`, `npm run build`, `cargo test`,
    `cargo clippy --all-targets` and `cargo fmt --check`.
  - Stop the dev server first, so `cargo` can rebuild the binary on Windows.
  - Done when: all pass, or a gate that can't run locally is recorded in `plan.md` with
    the reason.
  - Commit: `chore(CQR-201): run the quality gates`, only if this task changed a file.
  - Result, 2026-12-04, with the dev server stopped: all seven pass. `types:check`
    clean. `check`: 45 files formatted, no warnings in 37. `npm test`: 15 of 15.
    `build`: done. `fmt --check` and `clippy --all-targets` clean. `cargo test`: 20, that
    is 18 in `tests/auth.rs`, plus Welcome and `/api/version`. The count corrected as-built
    note 4 in `plan.md`, which said 20 for `auth.rs` alone.

- [x] **8. Update `.specs/` to as-built (mandatory)**
  - `architecture.md`: move Auth, the new frontend folders and the shared user from
    intended to implemented. Update the test count in the quality gates.
  - `features/admin-ui/README.md`: mark sign in and out implemented.
  - `roadmap.md`: mark CQR-201 done.
  - `.specs/README.md`: refresh the current status and the build status.
  - `.cycles/README.md`: set this cycle's status to implemented, with a short summary.
  - `plan.md`: record each as-built delta.
  - Commit: `docs(CQR-201): record the as-built sign in and sign out`.
  - Result, 2026-12-04: all six updated, marked implemented but not merged.
    `architecture.md` also gains the shared props in the request flow, the throttle's
    rate, and three known gaps: no production user creation, no history encryption,
    and the local `.env`'s memory sessions. Lines that said no page renders the kit now
    name the sign-in page, and the admin UI doc records that CQR-198's production
    bundle check is settled. `plan.md` holds as-built notes 1 to 5, written with the
    tasks that caused them.

- [x] **9. Update Linear**
  - Comment on CQR-201 with the decisions that changed the ticket: seeder only, no
    console command, lockout as a form error, the shared `auth.user`.
  - Comment on CQR-200: the user menu reads `auth.user` (`id`, `name`, `email`), Sign out
    is `<DropdownItem href="/logout" method="post">`, and the browser check of signing out
    happens there.
  - Comment on CQR-202: mark the dashboard `#[laravel::auth::page(home)]`, change the
    sign-in fallback in `session::store` from `welcome::show` to the dashboard, and
    decide on Inertia history encryption once pages sit behind auth.
  - Move CQR-201 to Done when the branch merges.
  - Result, 2026-12-04: CQR-201 moved to In Progress when task 1 started. The three
    comments are posted, on CQR-201, CQR-200 and CQR-202. The CQR-202 comment also says
    `tests/auth.rs` expects `/` after sign-in, so those tests change with the fallback.
    Moving CQR-201 to Done waits for the merge into `main`, so this task stays in
    progress.
  - Merged 2026-12-04: `main` fast-forwarded to `1f6a530`, and CQR-201 moved to Done
    the same day, with a comment.

- [x] **10. Hand off**
  - The repo has no git remote, so there is no PR. Report the branch, the commits and the
    as-built notes, and leave the merge into `main` to the user.
  - Result, 2026-12-04: handed off on `feat/add-sign-in-and-sign-out`, 12 commits ahead
    of `main` with this one. Code changes: 8 files, 437 lines added and 1 removed, 279 of
    them in `tests/auth.rs`. The merge is the user's call. The dev database `laravel` now
    exists locally, migrated and seeded. The untracked `.claude/launch.json` stays out of
    the branch.
