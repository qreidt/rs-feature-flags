# Request: Add sign in and sign out

|                  |                                                                                                                                                                                                                                  |
|------------------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-201](https://linear.app/cqr/issue/CQR-201/add-sign-in-and-sign-out), team `CQR`, project "rs-feature-flags", milestone "v1 · Core". Step 6 of 7 in the [Catalyst integration plan](https://claude.ai/artifact/FRkUkSYTw1faLVqmVawSME). Created 2026-12-04. |
| **Branch**       | `feat/add-sign-in-and-sign-out`, cut from `main` at `74c21e3` (`docs(CQR-198): mark the cycle merged and closed`).                                                                                                                |
| **User framing** | "Start a cycle for CQR 201. Write request.md, plan.md and tasks.md." The ticket: admins can sign in and out.                                                                                                                     |
| **Type**         | Feature. The first routes behind auth, a page, a console command and tests.                                                                                                                                                      |
| **Size**         | Small to medium. The ticket estimates 2 hours. It is the first cycle with Rust handlers and feature tests.                                                                                                                       |
| **Blocked by**   | [CQR-198](https://linear.app/cqr/issue/CQR-198), Catalyst links through Inertia. Done on `main`.                                                                                                                                 |
| **Blocks**       | [CQR-202](https://linear.app/cqr/issue/CQR-202), the dashboard behind auth.                                                                                                                                                      |
| **Related**      | [CQR-200](https://linear.app/cqr/issue/CQR-200), the sidebar shell, still in the backlog. Its user menu holds the Sign out item that posts to the `/logout` route this cycle adds.                                               |
| **Refined**      | 2026-12-04, one round of four questions, nine decisions. They are folded into the end of this file. There is no `refined-brief.md` for this cycle.                                                                              |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Problem

Nobody can sign in. `src/app.rs` registers a session guard for `User`, and the `users`
and `sessions` tables exist, but there is no login route, no login page and no way to sign
out. The only way to get a user is the development seeder. CQR-202 can't put the
dashboard behind auth until this lands, and CQR-200's Sign out item has nothing to post to.

## Requested change

From the ticket:

- **Frontend:** an auth layout wrapping Catalyst's `AuthLayout`, and a login page ported
  from the kit demo's `(auth)/login/page.tsx` that submits with Inertia's `<Form>`.
- **Backend:** login and logout handlers and routes on the existing session guard, per
  the `auth-and-authorization` skill and the installed framework docs. No Laravel PHP
  APIs.
- **First admin:** a seeder or a console command that creates the first admin user.

Decisions already in the ticket: no public sign-up in v1, and the first admin comes from
a seeder or a console command.

## What the framework and the app show

Checked on 2026-12-04 against this repo at `74c21e3` and the installed `laravel-rust`
0.2.0 docs (`authentication.md`, `rate-limiting.md`, `console.md`, `inertia.md`,
`testing.md`).

**Signing in.** A handler takes `Auth<User>` and a `#[laravel::input]` form, and calls
`auth.attempt(&email, &password)`:

- The form's password field is `laravel::hash::Password`, which keeps the plain text out
  of logs.
- `#[transform(lowercase)]` on the email matters here. PostgreSQL compares text
  case-sensitively, so `Admin@x.com` wouldn't match `admin@x.com` otherwise.
- Wrong credentials come back as a validation error on `email`, "These credentials do not
  match our records.", with a redirect back. Inertia's `<Form>` shows it under the field.
- On success, `attempt` regenerates the session ID. `.remember(true)` adds a 400-day
  "remember me" cookie.
- `Redirect::intended(fallback)` returns the user to the page `Authenticate` bounced them
  from, or to the fallback.

**Marking and guarding pages.** `#[laravel::auth::page(login)]` on the login handler tells
`Authenticate` where to send guests. `RedirectIfAuthenticated` sends signed-in users away
from guest-only pages, to the handler marked `#[laravel::auth::page(home)]`, or to `/` when
none is marked. There is no home page until CQR-202's dashboard.

**Signing out.** `auth.logout()` clears the session, regenerates the session ID and the
CSRF token, and invalidates "remember me" cookies on every device. The docs pair it with
Inertia history encryption, `encrypt_history(true)` in `HandleInertiaRequests` and
`inertia.clear_history()` on logout, so the back button can't restore admin pages.

**Throttling.** The `auth-and-authorization` skill says to rate-limit login. The docs'
pattern counts only failures: `rate_limit::check` before the attempt, `hit` on failure,
`clear` on success, keyed by email and IP, with `Limit::per_minute(5)`. Propagating the
check with `??` answers `429`, which on an Inertia route renders the `Error` page instead of
the form. Counters live in the default cache store, `database` per `.env.example`. Tests
get an in-memory cache.

**Creating users.** `create!(User { .. })` hashes the password. The `database` seeder
already creates "Test User", `test@example.com`, with the factory's password `password`.
`console.md` shows a `user:create` command that prompts for a name, an email and a hidden
password, with test helpers `expects_question` and `expects_password`.

**Shared props.** `HandleInertiaRequests` shares `name` and `status` only. The docs read
the signed-in user there with `request.user()`. `User` serializes its `id`, `name`,
`email`, `email_verified_at` and timestamps. `password` and `remember_token` are skipped.

**Testing.** `post("/login").form(..)`, `assert_authenticated_as`, `assert_guest`,
`assert_invalid(&["email"])`, `assert_inertia().component(..)` and `with_cookies_from`
cover the ticket's tests. Today there are two: the Welcome page renders, and
`/api/version` reports the version.

**The kit.** `auth-layout.tsx` centers its children in a card. The demo login page has a
logo, a heading, email and password fields, a Remember me checkbox, a "Forgot password?"
link and a "Sign up" link. It uses Next's `metadata` for the title. The app has no logo,
and forgot-password and sign-up are out of scope per
[`features/admin-ui/README.md`](../../features/admin-ui/README.md).

**Nothing in the UI signs out yet.** CQR-200's user menu is the planned Sign out button,
and it isn't built. Until then, `POST /logout` is reachable from tests and from a form
only.

## Scope as briefed

**In:**

- `resources/js/layouts/auth-layout.tsx` and `resources/js/pages/Auth/Login.tsx`.
- Handlers and routes for `GET /login`, `POST /login` and `POST /logout`.
- A seeder or a console command for the first admin.
- Feature tests for a successful login, a wrong password and logout.
- `.specs/`: `architecture.md` (Auth), `features/admin-ui/README.md`, `roadmap.md`,
  `.specs/README.md` and the cycles index.

**Out:**

- Sign-up, forgot password, password reset and email verification.
- Roles. Every signed-in user is an admin in v1.
- The dashboard, `/` redirects and removing Welcome (CQR-202).
- The sidebar shell and its Sign out menu item (CQR-200).

## Acceptance criteria as briefed

From the ticket:

1. `GET /login` renders `Auth/Login` inside Catalyst's `AuthLayout`.
2. Correct credentials sign the user in and redirect to `/`.
3. A wrong password shows a validation error on the form.
4. `POST /logout` signs the user out and redirects to `/login`.
5. A seeder or console command creates the first admin user.
6. Feature tests cover a successful login, a wrong password and logout, and `cargo test`
   passes.

The repo's other gates also apply: `npm run types:check`, `npm run check`, `npm test`,
`npm run build`, `cargo clippy --all-targets` and `cargo fmt`.

## Questions to settle before the spec

One round, as `refine-request` asks.

1. **How is the first admin created?** A `user:create` console command works in
   production. The seeder already creates `test@example.com` with a known password, which
   suits local development only. Both, the command only, or the seeder only?
2. **Remember me?** Keep the kit's checkbox, which sets a 400-day cookie that logout
   clears on every device, or drop it so a sign-in lasts one session?
3. **Too many failed attempts.** Show the lockout as an error on the email field, or let
   the framework answer `429`, which renders the Inertia `Error` page?
4. **What else ships here?** Sharing the signed-in user with every page, which CQR-200's
   user menu needs. Inertia history encryption, so the back button can't show admin pages
   after sign-out. A temporary Sign out button for manual checks before CQR-200 exists.

## Decisions of the refinement round

Numbered by decision, not by question. Decisions 1 to 6 answer the four questions.
Decisions 7 to 9 were settled without a question, from the docs and the repo's
conventions.

1. **The seeder is the only way to get a user** (question 1). The existing `database`
   seeder stays as it is: "Test User", `test@example.com`, password `password`, for local
   development. No console command. Accepted: there is no way to create a user in
   production. That is recorded as a known gap, for a later ticket. A feature test proves
   the seeded user can sign in, which covers acceptance criterion 5.

2. **Remember me stays** (question 2). The form keeps the kit's checkbox. Checked, the
   sign-in sets the framework's 400-day cookie. Signing out clears it on every device.

3. **A lockout is a form error** (question 3). After 5 failed attempts in a minute for
   the same email and IP, the sign-in form shows an error on the email field with the
   seconds left to wait. No `429` page. A successful sign-in resets the count.

4. **Every page gets the signed-in user** (question 4). The shared props gain
   `auth.user`, holding the `id`, `name` and `email`, or `null` for a guest. CQR-200's
   user menu reads it.

5. **No Inertia history encryption in this cycle** (question 4, not picked). Accepted:
   after sign-out, the back button can still show pages from the browser's history. No
   page is behind auth until CQR-202, so this is recorded as a known gap for then.

6. **No temporary Sign out button** (question 4, not picked). Feature tests cover sign
   out. The manual check of signing out in a browser moves to CQR-200.

7. **One handler module, named for the resource.** Signing in creates a session and
   signing out destroys it, so `src/http/handlers/session.rs` has `create` (the page),
   `store` (sign in) and `destroy` (sign out), per `AGENTS.md`'s resource verbs.

8. **Where people land.** After signing in, `Redirect::intended` falls back to `/`. After
   signing out, the redirect goes to `/login`, as the ticket says. A signed-in visit to
   `/login` goes to `/`, since no handler is marked as home until CQR-202.

9. **There is a `scenarios.feature`.** CQR-198's decision 6 left business-level
   scenarios to start with this cycle, the first one with a user flow.

## Spec deltas

[`plan.md`](./plan.md) has the full delta. In short:

- `architecture.md`: Auth moves from "session guard, no routes" to the routes, the
  throttle and the shared user. The frontend structure gains `layouts/`, `pages/Auth/`
  and `types/`. Known gaps gain "no way to create a user in production" and "no history
  encryption".
- `features/admin-ui/README.md`: the sign-in page's design decisions.
- `product.md`: users come from the seeder, not "a seeder or a console command".
- `roadmap.md`, `.specs/README.md` and the cycles index: CQR-201's status.

## Vocabulary

"Sign in" and "sign out" are the words on screen. Routes, handlers and the framework's
API say "login" and "logout". "Admin" is any signed-in user, since v1 has no roles.
