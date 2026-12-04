# Architecture spec

## Stack

| Layer           | Technology                                                       | Version                                      | Status          |
|-----------------|------------------------------------------------------------------|----------------------------------------------|-----------------|
| Backend         | Laravel for Rust, Rust edition 2024                              | `laravel-rust` 0.2.0, features `database-postgres`, `redis`, `sqs` | implemented     |
| Database        | PostgreSQL                                                       | `DB_CONNECTION=postgres`                     | implemented     |
| Sessions, cache, queue | Database drivers                                          | per `.env.example`                           | implemented     |
| Frontend bridge | Inertia v3                                                       | `@inertiajs/react` 3.8                       | implemented     |
| UI              | React, TypeScript (strict)                                       | React 19.3, TypeScript 5.9                   | implemented     |
| Styling         | Tailwind CSS v4 through `@tailwindcss/vite`, theme in `app.css`  | 4.3                                          | implemented     |
| Build           | Vite Plus (`vp dev`, `vp build`, `vp check`)                     | `vite-plus` 1.8                              | implemented     |
| UI kit          | Catalyst, copied into `resources/js/components/catalyst/`, on `@headlessui/react`, `motion`, `clsx` and `@heroicons/react` | 2.2.10, 15.0.1, 2.1.1, 2.2.0. See [admin UI](./features/admin-ui/README.md) | implemented, CQR-196 and CQR-197 |

The project was scaffolded by the laravel-rust installer 0.5.1, per the first commit.

## Repository layout

From `AGENTS.md`:

- `src/app.rs`: application configuration, migrations, auth, routing and middleware.
- `src/routes/`: `web.rs`, `api.rs` and `channels.rs`.
- `src/http/handlers/`: request handlers, one module per resource.
- `src/http/middleware/`: middleware, including `HandleInertiaRequests`.
- `src/models/`: models, with each model's factory and policy in the same file.
- `src/config/`, `src/console/`, `src/events/`, `src/listeners/`.
- `database/migrations/`: forward-only SQL migrations.
- `resources/js/pages/`: Inertia page components.
- `tests/`: feature tests with `#[laravel::test]`.

## Request flow

1. A route in `src/routes/web.rs` maps to a handler in `src/http/handlers/`.
2. The handler returns `inertia::render("Page", props! { ... })`.
3. `HandleInertiaRequests` adds the shared props.
4. `resources/views/app.html` loads the Vite entry `resources/js/app.tsx` and the page
   component `resources/js/pages/<Page>.tsx`.
5. Later visits go through Inertia's client-side router and return JSON.

API routes live in `src/routes/api.rs` under `/api`. Today there is one, `GET
/api/version`.

## Frontend structure

**Implemented:**

- `resources/js/app.tsx`: `createInertiaApp` with `serverHead`, and a progress bar in
  zinc 500, `#71717a` (CQR-199).
- `resources/js/pages/Welcome.tsx`, the starter's landing page, with a WebGPU terrain
  from `resources/js/welcome/` and the `vgpu` packages.
- `resources/js/pages/Error.tsx`, the Inertia error page.
- Font: `InterVariable` from `https://rsms.me/inter/inter.css`, loaded in `app.html`, with
  the `cv11` feature set in the `@theme` block of `app.css` (CQR-199).
- The `@/*` import alias points at `resources/js/`.
- `resources/js/components/catalyst/`: the kit's 27 components (CQR-196 and CQR-197),
  formatted to the repo's style, with two type-only lint fixes in `input.tsx` and
  `pagination.tsx`. No page imports them yet. `link.tsx` renders Inertia's `Link`, with
  props typed `InertiaLinkProps`, and warns in development about non-app URLs (CQR-198).
- `resources/js/lib/app-href.ts`: `isAppHref`, the pure check behind that warning, with
  its unit test `app-href.test.ts` beside it (CQR-198).

**Intended,** through the Catalyst tickets:

- `resources/js/layouts/app-layout.tsx`, the sidebar shell (CQR-200).
- `resources/js/layouts/auth-layout.tsx`, `pages/Auth/Login.tsx` and
  `resources/js/types/index.ts`, the type of the shared props (CQR-201).
- `pages/Dashboard.tsx`, and the Welcome page and `vgpu` removed (CQR-202).

## Auth

**Implemented:** `src/app.rs` configures a session guard for the `User` model.

**Intended (CQR-201),** specified in the cycle
[`cqr-201-add-sign-in-and-sign-out`](./.cycles/cqr-201-add-sign-in-and-sign-out/plan.md):

- `src/http/handlers/session.rs`: `create` renders `Auth/Login` and is marked
  `#[laravel::auth::page(login)]`, `store` signs in with `Auth<User>::attempt`, and
  `destroy` signs out.
- Routes: `GET /login` and `POST /login` behind `RedirectIfAuthenticated`, and
  `POST /logout` behind `Authenticate`.
- Emails are lowercased before the attempt, since PostgreSQL compares text
  case-sensitively.
- "Remember me" sets the framework's 400-day cookie. Signing out invalidates it on every
  device.
- A throttle allows 5 failed attempts per minute per email and IP, on the default cache
  store. A lockout is a validation error on `email`, not a `429`.
- `HandleInertiaRequests` shares `auth.user`: `id`, `name` and `email`, or `null`.
- After signing in, `Redirect::intended` falls back to `/`. After signing out, the user
  lands on `/login`.
- Users come from the `database` seeder only: `test@example.com`, password `password`,
  for local development. There is no public sign-up and no way to create a user in
  production yet.
- No Inertia history encryption yet. After signing out, the back button can still show
  pages from the browser's history.

## Data

**Implemented:** migrations for `users`, `cache` and `jobs`. One model, `User`.

**Planned:** the flag, environment, rule and key tables arrive with features 1 to 6.

## Quality gates

| Command               | What it checks                                                                                           |
|-----------------------|----------------------------------------------------------------------------------------------------------|
| `cargo test`          | Feature tests. The starter has two: the Welcome page renders, and `/api/version` reports the version    |
| `cargo clippy --all-targets` | Rust lint                                                                                        |
| `cargo fmt`           | Rust format                                                                                              |
| `npm run types:check` | `tsc --noEmit` over `resources/js/**`, strict                                                            |
| `npm run check`       | `vp check`. Lint with `denyWarnings`, `typeAware` and `typeCheck`. Format with 4-space indent, single quotes, print width 120. Markdown and `resources/views/` are not formatted |
| `npm run build`       | Production frontend build                                                                                |
| `npm test`            | `vp test`, the Vitest 5.1 bundled with Vite+, run once over `resources/js/**/*.test.ts`. Unit tests only, no DOM. Today: the 15-row `isAppHref` table (CQR-198) |

## Known technical gaps

- No git remote and no CI. The quality gates run locally only.
- The development machine runs Node 22.14.0, below the `^22.18.0` that `package.json`
  and `vite-plus` require. npm warns on install. `vp check` and `vp build` still pass.
- `npm audit` reports 2 high findings, both from `vgpu` through
  `@modelcontextprotocol/server` below 2.3.0. CQR-202 removes `vgpu`.
- No login, so no page is behind auth yet.
- `APP_NAME` is still `Laravel` in `.env.example`.
- Tailwind's automatic source detection scans `.specs/`, so class names mentioned in the
  docs end up in `app.css`. Today that's one unused `.font-serif` rule.
  `@source not '../../.specs';` in `app.css` would stop it.
- The Welcome page and its WebGPU terrain are starter placeholders.
