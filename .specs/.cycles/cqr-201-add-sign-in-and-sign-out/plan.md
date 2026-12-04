# Plan: Sign in and sign out

CQR-201. Refined 2026-12-04. The decisions are at the end of
[`request.md`](./request.md), and the acceptance scenarios are in
[`scenarios.feature`](./scenarios.feature).

**Size:** small to medium, about 2 hours. The first Rust handlers, routes and feature
tests in the repo, and the first page built from the Catalyst kit.

## What changes

The delta from the current state in [`architecture.md`](../../architecture.md) and
[`features/admin-ui/README.md`](../../features/admin-ui/README.md):

| Area                         | Today                                    | After this cycle                                                                  |
|------------------------------|------------------------------------------|-----------------------------------------------------------------------------------|
| Routes, `src/routes/web.rs`  | `/` and the 404 fallback                 | Plus `GET /login` and `POST /login` for guests, and `POST /logout` for signed-in users |
| Handlers                     | `welcome`                                | Plus `session`: `create`, `store` and `destroy`                                    |
| Login throttle               | None                                     | 5 failed attempts per minute per email and IP, shown as a form error              |
| Shared props                 | `name`, `status`                         | Plus `auth.user`: `{ id, name, email }`, or `null` for a guest                    |
| Frontend                     | Pages `Welcome` and `Error`, no layouts  | Plus `layouts/auth-layout.tsx`, `pages/Auth/Login.tsx` and `types/index.ts`       |
| First admin                  | The seeder's `test@example.com`          | Unchanged, now covered by a feature test                                         |
| Feature tests                | 2                                        | Plus `tests/auth.rs`                                                              |

## Approach

### 1. The sign-in page

**`resources/js/layouts/auth-layout.tsx`** wraps the kit's `AuthLayout`, imported under
another name so the two don't clash. The page attaches it as an Inertia persistent
layout. Check the Inertia v3 docs for the current syntax, since CQR-200 attaches the app
layout the same way.

**`resources/js/pages/Auth/Login.tsx`** is the kit demo's login page, ported:

- `<Head title="Sign in" />` for the tab title, in place of Next's `metadata`.
- Inertia's `<Form action="/login" method="post">`, with `errors` and `processing` from
  its render prop. Clear the password after a failed attempt, with `resetOnError` if
  Inertia v3's `<Form>` has it.
- Catalyst's `Field`, `Label`, `Input` and `ErrorMessage` for email and password, with
  `invalid` set when the field has an error. `autoComplete="username"` and
  `autoComplete="current-password"`, and `autoFocus` on email.
- `CheckboxField` with `Checkbox name="remember"` and the label "Remember me" (decision
  2). See the checkbox risk below.
- `Button type="submit"`, labelled "Sign in", disabled while `processing`.
- Heading: "Sign in to your account".
- Dropped from the demo: the logo, which the app doesn't have, the "Forgot password?"
  link and the "Sign up" line. Both flows are out of scope.

Every link and import stays inside the app. The kit components import each other
relatively, and the page imports them with the `@/components/catalyst/...` alias.

### 2. Sign in

`src/http/handlers/session.rs`, registered in `handlers/mod.rs`. Sketch from
`authentication.md`, to check against the compiler:

```rust
#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("Auth/Login", ())
}

pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    // The throttle from approach 3 wraps this call.
    auth.attempt(&login.email, &login.password)
        .remember(login.remember)
        .await?;

    Ok(Redirect::intended(welcome::show, ()))
}
```

- `#[laravel::auth::page(login)]` makes `Authenticate` send guests here. It also stores
  the page they wanted, for `Redirect::intended`.
- `#[transform(lowercase)]` matters on PostgreSQL, which compares text case-sensitively.
- Wrong credentials: `attempt` returns the framework's validation error on `email`,
  "These credentials do not match our records.", and redirects back.
- The fallback is `welcome::show`, which serves `/` today (decision 8). CQR-202 changes
  it to the dashboard and marks the dashboard `#[laravel::auth::page(home)]`.

Routes, in `src/routes/web.rs`, before the fallback:

```rust
route.middleware(RedirectIfAuthenticated).group(|route| {
    route.get("/login", session::create);
    route.post("/login", session::store);
});

route.middleware(Authenticate).group(|route| {
    route.post("/logout", session::destroy);
});
```

CSRF needs nothing extra. `PreventRequestForgery` sets the `XSRF-TOKEN` cookie on `web`
routes, and Inertia's client sends it back.

### 3. Throttle failed sign-ins

Decision 3. Count failures only, from `rate-limiting.md`'s "Counting only some
attempts", but turn the lockout into a form error instead of letting `??` answer `429`:

```rust
let limit = Limit::per_minute(5);
let key = format!("login:{}|{}", login.email, login.request().ip());

if let Err(throttled) = rate_limit::check(&key, limit).await? {
    let seconds = throttled.retry_after().as_secs().max(1);
    invalid!(email => format!("Too many sign-in attempts. Try again in {seconds} seconds."));
}

if let Err(error) = auth.attempt(&login.email, &login.password).remember(login.remember).await {
    rate_limit::hit(&key, limit).await?;
    return Err(error);
}

rate_limit::clear(&key).await?;
```

The email is already lowercase from the transform, so `Admin@x.com` and `admin@x.com`
share a counter. Counters use the default cache store: `database` in development, per
`.env.example`, and `memory` in tests, per `src/testing.rs`.

### 4. Sign out

```rust
pub async fn destroy(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(redirect!(session::create))
}
```

`logout` clears the session, regenerates the session ID and the CSRF token, and
invalidates "remember me" cookies on every device. No `clear_history`, per decision 5.
If `redirect!` doesn't take a handler path here, use `Redirect::to("/login")`.

A guest who posts to `/logout` hits `Authenticate` first and is sent to `/login`.

### 5. Share the signed-in user

Decision 4. In `HandleInertiaRequests::share`, from `inertia.md`'s "Shared data", but
with only the three fields the menu needs:

```rust
let user: Option<User> = request.user().await?;

Ok(props! {
    name => laravel::config().app.name.clone(),
    status => /* unchanged */,
    auth => json!({
        "user": user.map(|user| json!({ "id": user.id, "name": user.name, "email": user.email })),
    }),
})
```

`email_verified_at` and the timestamps stay out, and `password` and `remember_token`
can't serialize anyway. The framework caches the user per request, so the handler's
`Auth<User>` doesn't query again.

**`resources/js/types/index.ts`** holds the shared props type: `name`, `status` and
`auth.user`. Use Inertia v3's global page props typing if it has one, so `usePage()` is
typed everywhere. Otherwise export `SharedProps` for `usePage<SharedProps>()`.

### 6. Feature tests

`tests/auth.rs`, one test per behavior, using factories and `app.seed`:

| Test                                         | Checks                                                                  |
|----------------------------------------------|-------------------------------------------------------------------------|
| The sign-in page renders                     | `GET /login` is `Auth/Login`                                            |
| An admin can sign in                         | Redirect to `/`, `assert_authenticated_as`                              |
| The email is not case-sensitive              | A mixed-case email signs in                                             |
| A wrong password is rejected                 | `assert_invalid(&["email"])`, `assert_guest`                            |
| An unknown email is rejected                 | Same as above                                                           |
| Remember me                                  | A sign-in with `remember` set succeeds, and sets a remember cookie if the test response exposes cookies |
| Five failures lock the form                  | The sixth attempt, with the right password, gets the "Too many sign-in attempts" error and stays a guest |
| A signed-in admin skips the sign-in page     | `GET /login` with `acting_as` redirects to `/`                          |
| An admin can sign out                        | `POST /logout` redirects to `/login`, `assert_guest`                    |
| A guest can't sign out                       | `POST /logout` as a guest redirects to `/login`                         |
| The seeded admin can sign in                 | `app.seed(seeders::database)`, then `test@example.com` and `password`   |
| Pages get the signed-in user                 | `GET /` with `acting_as` has `auth.user.email` and no `auth.user.password`. As a guest, `auth.user` is `null` |

The Welcome test stays as it is.

### 7. Check it in a browser

On the dev server, after `laravel db:seed`:

- Sign in as `test@example.com`. The page lands on `/`.
- A wrong password shows the error under the email field, and the password field is
  cleared.
- Five wrong passwords, then the lockout message with the seconds left.
- With Remember me checked, the browser holds a `remember_*` cookie.
- Light and dark mode, and a phone-width window, since this is the first Catalyst page.

Signing out in the browser waits for CQR-200's menu (decision 6).

### 8. Bring `.specs/` to as-built

Mark the intended items from this refinement as implemented, record deviations as
as-built notes below, and update the cycles index, `roadmap.md` and `.specs/README.md`.

## Out of scope

- A `user:create` command, or any way to create users in production (decision 1).
- Inertia history encryption (decision 5).
- A Sign out button anywhere in the UI. CQR-200 adds it to the user menu.
- Sign-up, forgot password, password reset and email verification.
- Roles and policies.
- The dashboard, the `home` page marker, `/` redirects and removing Welcome (CQR-202).

## Risks

- **The Catalyst checkbox may not post a value `bool` accepts.** Headless UI's
  `Checkbox` with a `name` renders a hidden input, and its default value may be `on`.
  Check what the form sends. If `remember: bool` rejects it, give the checkbox
  `value="1"` or another value the input accepts, and cover it in the Remember me test.
- **Rendering `Auth/Login` in a test goes through `app.html`'s Vite tags.** The Welcome
  test shows that works, but the page file must exist before the first backend test,
  which is why the page is task 1.
- **The sketches are from the docs, not compiled.** `Redirect::intended`, `redirect!`,
  `invalid!` with a `format!` message and `retry_after` are the ones to watch. Follow
  the compiler and record changes as as-built notes.
- **The throttle key uses the client IP.** Behind a proxy every client could share one
  IP. There is no proxy today, so this is noted for deployment.
- **The seeded password is `password`.** Acceptable for local development (decision 1).
  The seeder must not run in production, and the framework refuses to seed in
  production without forcing it.

## Delivery

- Branch `feat/add-sign-in-and-sign-out`, after the `cycle` commit `a75ed06`.
- One commit per task, in the style `feat(CQR-201): …`, `test(CQR-201): …` and
  `docs(CQR-201): …`, each with its `tasks.md` checkbox.
- The repo has no git remote, so there is no PR. Merging into `main` is the user's call
  when the tasks are done.

## As-built notes

1. **The throttle is a rate, not a one-minute lockout.** `Limit::per_minute(5)` frees
   one attempt about every 12 seconds rather than locking the form for a full minute
   after the fifth failure. In the browser, the sixth quick attempt said "Try again in 4
   seconds." A sustained attack still gets at most 5 guesses a minute per email and IP,
   which is what the limit is for. The message shows the real wait, so the copy holds.
   Scenario 4, "lock the sign-in form for a while", stays true.

2. **The local `.env` keeps sessions and the cache in memory,** not in the database as
   `.env.example` does. Locally, a server restart signs everyone out except through a
   remember cookie, and resets the throttle. Nothing in the code depends on the driver.

3. **The checkbox risk didn't happen.** Headless UI's checkbox posts `"on"`, and the
   framework reads `"on"` into `remember: bool` from both form and JSON bodies. The
   checkbox keeps its default value.

4. **Two decisions about the tests, beyond the plan's table.** `tests/auth.rs` has 18
   tests, not 12. The extra ones prove Remember me end to end (no cookie without it, the
   cookie alone signs the admin back in, and signing out makes an old cookie useless),
   and the throttle's edges (the email's case doesn't dodge it, and success resets it).

5. **The kit's development warning stays out of production.** CQR-198 left this check
   to CQR-200, the first ticket expected to import the kit. The sign-in page imports it
   first: the built `Login` chunk has no "is not an app URL" string.

6. **A second browser run, after the hand-off, covered what task 6 couldn't.** After a
   dev server restart, which wipes the in-memory sessions, `/login` still redirected to
   `/` as Test User, so the `remember_web` cookie works in a real browser. A
   `POST /logout` sent from the page with its CSRF token landed on `/login`, and
   `/login` then showed the form with `auth.user` set to `null`, so signing out also
   ended the remember cookie. Then a fresh sign-in through the form as
   `test@example.com` landed on `/` with `auth.user` set. CQR-200 still owns checking
   the Sign out menu item itself.

7. **`app.html` gained the kit's root colors.** Running the sign-in for the user in a
   pane 838 px wide, in dark mode, showed the form as white text on a white page. Below
   1024 px the kit's `AuthLayout` paints no background, and the kit's demo puts the
   page colors on `<html>` instead: `text-zinc-950 antialiased lg:bg-zinc-100
   dark:bg-zinc-900 dark:text-white dark:lg:bg-zinc-950`. `app.html` had only
   `antialiased` on `<body>`. Task 6 missed it because it checked dark mode at 1024 px
   and the phone width in light mode. The classes now sit on `<html>`, as in the demo.
   Welcome and Error paint their own white background, so they don't change. Checked
   in the built-in browser at 838 px in dark mode, then signed in through the form.

8. **Merged by fast-forward.** The user approved the merge on 2026-12-04, after the
   fix in note 7. `main` had not moved since the branch was cut at `74c21e3`, so
   `git merge --ff-only` moved it to `1f6a530` with no merge commit. All seven gates
   passed on that commit first. The branch `feat/add-sign-in-and-sign-out` still exists
   and points at the same commit.
