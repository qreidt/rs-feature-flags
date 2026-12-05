# rs-feature-flags canonical spec

Snapshot date: 2026-12-04. First snapshot, seeded by the CQR-196 cycle.

This directory is the canonical product and architecture spec for `rs-feature-flags`. It
describes what the service is meant to be, what is implemented, and what is planned.

## Current status

- Product type: a self-hosted feature flag and experimentation service, in the spirit of
  GrowthBook
- Backend: Laravel for Rust, crate `laravel-rust` 0.2.0, on PostgreSQL
- Frontend: Inertia v3, React 19, TypeScript and Tailwind CSS v4, built with Vite Plus
- Implemented: the framework starter, with an Inertia error page, `GET /api/version`
  and a `users` table. On top of it, sign in at `/login` and sign out at
  `POST /logout`, with Remember me, a throttle on failed attempts and the signed-in user
  shared with every page (CQR-201). Then the sidebar shell around a dashboard at
  `/dashboard`, behind auth, with `/` redirecting there and history encryption on
  (CQR-200 and CQR-202, not merged yet)
- In progress: the admin UI foundation on the Catalyst kit, CQR-196 to CQR-202. CQR-196
  and CQR-197 are done: the kit's packages and its 27 components, first rendered by the
  sign-in page. CQR-198 and CQR-199 are done: Catalyst links go through Inertia with a
  development warning for non-app URLs, and the app renders in Inter. CQR-201 is done:
  sign in and sign out. CQR-200 is implemented with CQR-202 folded in, on
  `feat/build-the-app-shell-layout`, waiting to merge: the sidebar shell, the dashboard,
  the Welcome page removed and history encryption
- Not implemented yet: all 16 roadmap features
- Build status, 2026-12-05, on `feat/build-the-app-shell-layout`: `npm run types:check`,
  `npm run check`, `npm test` (15 tests), `npm run build`, `cargo fmt --check`,
  `cargo clippy --all-targets` and `cargo test` (26 tests) all pass

## Document map

- [product.md](./product.md): what the service is, who uses it, the feature set, the
  domain glossary and the scope boundaries
- [architecture.md](./architecture.md): the stack, the repository layout, the request
  flow, auth, data and the quality gates
- [roadmap.md](./roadmap.md): the three milestones, the foundation tickets and the risks
- [.cycles/README.md](./.cycles/README.md): the index of work cycles, one folder per
  Linear issue
- [features/admin-ui/README.md](./features/admin-ui/README.md): the web admin built on
  the Catalyst kit

## Sources

- The Linear project [rs-feature-flags](https://linear.app/cqr/project/rs-feature-flags-d369576b8d31)
  (P-CQR-5) holds the milestones and tickets.
- The [roadmap artifact](https://claude.ai/artifact/B4qHKE3Kie52DEvV7u8YVT) holds the 16
  features with an API sketch for each. It is private to the project owner.
- The [Catalyst integration plan](https://claude.ai/artifact/FRkUkSYTw1faLVqmVawSME)
  holds the seven-step UI setup behind CQR-196 to CQR-202.

## Source of truth rules

- The checked-out repository is the source of truth for implemented behavior.
- Linear and the artifacts above are intent and roadmap inputs.
- When intent and code differ, this spec records both, plus the gap between them.
- Each doc marks its items as **implemented**, **intended** (specified in a cycle and in
  progress) or **planned** (on the roadmap, not specified yet).
