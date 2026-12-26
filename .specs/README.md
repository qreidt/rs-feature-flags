# rs-feature-flags canonical spec

Snapshot date: 2026-12-25. First snapshot 2026-12-04, seeded by the CQR-196 cycle.

This directory is the canonical product and architecture spec for `rs-feature-flags`. It
describes what the service is meant to be, what is implemented, and what is planned.

## Current status

- Product type: a self-hosted feature flag and experimentation service, in the spirit of
  GrowthBook
- Backend: Laravel for Rust, crate `laravel-rust` 0.5.0, on PostgreSQL, with the cache in Redis
- Frontend: Inertia v3, React 19, TypeScript and Tailwind CSS v4, built with Vite Plus
- Implemented: the framework starter, with an Inertia error page, `GET /api/version`
  and a `users` table. On top of it, sign in at `/login` and sign out at
  `POST /logout`, with Remember me, a throttle on failed attempts and the signed-in user
  shared with every page (CQR-201). Then the sidebar shell around a dashboard at
  `/dashboard`, behind auth, with `/` redirecting there and history encryption on
  (CQR-200 and CQR-202)
- Done: the admin UI foundation on the Catalyst kit, CQR-196 to CQR-202. The kit's
  packages and its 27 components, Catalyst links through Inertia, the Inter font, sign
  in and sign out, and the sidebar shell around the dashboard
- Done: feature 1, Feature flags, CQR-203 to CQR-207, merged into `main`. The `flags`
  table and `Flag` model, the list at `/flags` with example flags in the seeder, the
  flag page at `/flags/{key}`, the create form, and edit and delete. Key and type are
  fixed once a flag exists
- Done: feature 2, Environments, CQR-208 to CQR-212, merged into `main` as PRs #6 to
  #10. The `environments` table and `Environment` model, with `development`, `staging`
  and `production` in the seeder (CQR-208), the list and create form at `/environments`
  (CQR-209), edit and delete, with the key fixed once created (CQR-210), a switch per
  environment on each flag's page, stored in `flag_environments` (CQR-211), and an
  Environments column of badges in the flags list (CQR-212)
- Done: feature 3, Targeting rules, CQR-213 to CQR-219, merged into `main` as PRs #11
  to #17: the `targeting_rules` table and `TargetingRule` model, each rule owned by
  a `flag_environments` row, with its conditions in a `jsonb` list (CQR-213), and
  `evaluate`, which decides what a user gets for a flag from its rules and the user's
  attributes, checked against a 50-case fixture (CQR-214), and each environment's
  rules on the flag page, numbered sentences under its switch, with an example rule
  for `checkout-redesign` in the seeder (CQR-215), and a form to add a rule to a flag
  in one environment, with conditions validated against their operator and the served
  value against the flag's type (CQR-216), and editing and deleting a rule from its
  own page, reached from an "Edit" link on each rule (CQR-217), and Move up and Move
  down buttons per rule, which swap it with its neighbor (CQR-218), and a "Test
  attributes" section on the flag page, showing what each environment serves a given
  user, and why (CQR-219)
- Done: feature 4, Percentage rollouts, CQR-220 to CQR-223, merged into `main` as PRs
  #18 to #21. Each targeting rule stores an optional rollout percentage
  from 0 to 100 and the attribute that picks a user's bucket, `id` by default (CQR-220), and
  evaluation serves a rollout rule only to the users whose bucket falls inside it
  (CQR-221), and the rule form sets a rollout, which the flag page reads as "to 25% of
  users by `id`" (CQR-222), and each rollout rule's percentage changes from the flag
  page with its own field and Save (CQR-223)
- Done: feature 5, SDK connections, CQR-224 to CQR-233, merged into `main` as PRs #22
  to #28: the `sdk_connections` table and
  `SdkConnection` model, one app reading one environment, with a public client key that
  a model hook generates on create (CQR-224), and the list and create form at
  `/sdk-connections`, where each key has a Copy button (CQR-225), and a page per
  connection with its key and a note that it is public, where it is renamed or deleted
  (CQR-226), and `GET /api/sdk/{client_key}`, each environment's flags as one cacheable
  payload for apps, its URL on the connection page (CQR-229), kept in the server's memory
  until a flag, rule or environment changes (CQR-230), and the TypeScript SDK package in
  `sdk/`, whose `evaluate` passes the same fixtures as the server's (CQR-231), and its
  client, which loads the payload once and checks flags with no request each, shown as a
  snippet on the connection page (CQR-233)
- Done: feature 6, Server-side evaluation API, CQR-227, CQR-228 and CQR-232, merged
  into `main` as PRs #29 to #31, which completes v1 · Core: the `api_keys` table and `ApiKey` model, one backend's secret
  key for one environment, of which the table keeps only a SHA-256 hash and the first
  8 characters (CQR-227), and the list at `/api-keys`, newest first, each key shown by
  its prefix, the create form, after which the list shows the secret once with Copy,
  and delete behind a dialog (CQR-228), and `POST /api/evaluations`, which takes the
  secret as a bearer token and a user's attributes, returns every flag of the key's
  environment as the flag page would evaluate it, and answers a bad key with a JSON
  401, with a `curl` call to try it beside a new secret (CQR-232)
- Done: feature 7, Projects and roles, CQR-234 to CQR-243, squash-merged into `main` as
  PR #42. Every user has a role, viewer, editor or admin, shared with
  every page as `auth.user.role`. Users from before the column are admins, a user
  created without a role is a viewer, and the seeder adds one user per role (CQR-234).
  A policy per resource refuses a write the role doesn't allow with a 403: viewers
  change nothing, editors change flags, rules and SDK connections, and admins also
  change environments and API keys. Pages read `auth.can` and hide what the role
  can't use (CQR-235). An admin marks an environment protected from its form, and only
  admins then change a flag's switch, rules, order or rollouts there; the flag page
  shows an editor a lock in their place. The seeder protects `production` (CQR-236).
  Admins list users at `/users`, change roles and remove users, never their own and
  never the last admin (CQR-237). Admins invite someone by email and role, get a link
  to send themselves that works for 7 days, and revoke pending invitations (CQR-238).
  The invitee opens the link, picks a name and a password of at least 12 characters,
  and lands on the dashboard signed in with the invited role; a used, expired or
  revoked link is a 404 that says to ask for a new one (CQR-239). A flag may belong
  to one project, and a project with flags can't be deleted; the seeder puts
  `checkout-redesign` in `checkout` (CQR-240). Everyone reads `/projects`, each
  project's flag count linking to the flags list; admins create, rename and delete
  projects there, and one with flags can't be deleted until they move (CQR-241).
  Editors choose a flag's project on its forms and can move it later, the flag page
  links to its project's flags, and `/flags?project=checkout` or `?project=none`
  narrows the list, from a filter beside the heading (CQR-242). An SDK connection or
  API key may be limited to one project when it's created: its payload or
  evaluations then hold only that project's flags, a badge shows the project on the
  lists, and a project a connection or key reads can't be deleted (CQR-243). The ten
  stacked PRs were closed in favor of one, #42
- Done: feature 8, Revisions and audit log, CQR-244 to CQR-249, squash-merged into `main`
  as PRs #43 to #48. Each flag's default value, switches and
  rules belong to a numbered revision, every flag starts with revision 1 published,
  and payloads, the API, the flag page, the list and Test attributes read the
  published one, naming each rule by its `origin_id` (CQR-244). Every change to a
  switch, rule, order, rollout or default value goes to the flag's one shared draft,
  opened by the first change as a copy of the live revision; apps keep their payload,
  the flag page shows the draft under a banner with its change count and a read-only
  Live tab, Test attributes follows the tab, Discard drops the draft, and editors may
  draft changes to protected environments (CQR-245). `/flags/{flag}/revisions/{number}`
  reviews a draft against the live revision, environment by environment, and Publish
  makes it live with a comment in one transaction and one payload bump; only admins
  publish a draft that reaches a protected environment, and an empty one can't be
  published (CQR-246). `/flags/{flag}/revisions` lists every revision newest first with
  its status, people, date, comment and summary; a past revision reads against the one
  published before it and can be restored as a new draft, once no draft is open
  (CQR-247). Every admin write records an `audit_events` row, with the user's name
  copied, the subject's label, and what changed, in the write's transaction (CQR-248).
  `/audit-log` lists them as sentences for every role, 50 a page, filtered by user,
  subject type or `?flag=`, linking subjects that still exist, and the flag page shows
  its last five (CQR-249)
- Done: feature 9, Saved groups, CQR-250 to CQR-254, squash-merged into `main` as PRs
  #49 to #53. A saved group is a list of IDs on one attribute, `id` by default, or a
  set of conditions, kept by key in `saved_groups`, with `beta-testers` and
  `internal-staff` seeded (CQR-250). `/saved-groups` lists, creates, edits and deletes
  them, with an ID box that trims and drops repeats up to 10,000, the rule form's
  condition editor, "Used by" over live and draft rules, and a delete refused while
  any uses the group (CQR-251). Rules evaluate the four group operators, and the SDK
  payload, `POST /api/evaluations` and Test attributes carry the groups live rules use
  (CQR-252). The rule form picks a group of the operator's kind, and the flag page reads
  the rule by the group's name and size, linked (CQR-253). The TypeScript SDK, 0.2.0,
  evaluates them from the payload's groups (CQR-254)
- Done: feature 10, Attribute schema, CQR-255 to CQR-258, squash-merged into `main` as
  PRs #54 to #57. An attribute declares a key apps send, dots allowed, with a
  type of `string`, `number`, `boolean` or `enum` and the enum's values in order, a
  description, and whether it identifies a user or is archived, kept by key in
  `attributes`, with `id`, `email`, `country`, `plan` and `age` seeded (CQR-255).
  `/attributes` lists them by key with their rule and group counts; editors declare
  them, edit the values, description and identifier, archive and unarchive them, and
  delete one no rule or group uses (CQR-256). With any declared, rule and group forms
  pick declared attributes and only the operators and values their types allow, the
  server refuses the rest, and the flag page notes a rule on an attribute outside the
  schema (CQR-257). The flag page's Test attributes is a typed field per attribute,
  with Edit as JSON for other keys, and stays a JSON textarea with none declared
  (CQR-258)
- Done: feature 11, Live updates, CQR-259 to CQR-262, squash-merged into `main` as PRs
  #58 to #61, which completes v2 · Team features. `GET /api/sdk/{client_key}/stream` answers with server-sent events:
  a `payload` event carrying the payload's ETag on connect, and another whenever a change
  gives the connection's payload a new ETag. One `watch-sdk-payloads` tick per server
  process reads the payload version and the live connections once a second while any
  stream is open and wakes them; each stream rebuilds its own ETag only when the version
  moved. Idle streams get a comment every 25 seconds, end after an hour or when their
  connection is deleted, and send no end event, so `EventSource` reconnects. The
  connection page shows the Payload URL and the Stream URL (CQR-259). The TypeScript
  SDK, 0.3.0, takes `streaming: true` and an injectable `EventSource`: after the first
  load it opens the stream, refreshes past the browser's cache when an event's ETag
  differs from the one it holds, one refresh at a time, and calls `subscribe`
  listeners when the flags changed; `close()` stops it. The API exposes `etag` to
  other origins, and the connection page's snippet streams (CQR-260). Admins manage
  webhooks at `/webhooks`: a name, an https URL (or http to localhost), one
  environment or all, the events `flags.published` and `saved_group.updated`, and
  an Enabled switch. Each gets a `whsec_` signing secret, encrypted under the app key,
  shown on its page with Copy and Rotate. Creating, editing, rotating and deleting are
  audited without the secret, and the sidebar shows Webhooks to admins only
  (CQR-261). A publish queues `flags.published` for each environment it reaches, and
  creating, changing or deleting a saved group queues `saved_group.updated`, to the
  enabled webhooks hearing them. Each delivery is signed the Standard Webhooks way,
  with `webhook-id`, `webhook-timestamp` and `webhook-signature`, retried after 1
  minute, 5 minutes, 30 minutes and 2 hours, and recorded. The webhook's page lists
  the last 20 attempts and has Send test, which queues a `ping` and watches for it
  (CQR-262)
- Done: the Redesign milestone, CQR-263 to CQR-271, squash-merged into `main` as PRs #62
  to #70 on 2026-12-17. It adds no feature. The sidebar groups its links under Features,
  Delivery and Admin, and a top bar holds breadcrumbs and the account menu on every page
  (CQR-263). The other lists sit in cards under a shared header (CQR-264). The flag list
  has a search, a Drafts tab and a count of active rules (CQR-265). A flag's page is
  four tabs under one header: Overview, Review and publish, Test and History (CQR-266).
  Its Overview has a card of environments and a card of rules, marked New or Edited
  against the live revision (CQR-267). The default value changes there too, and the
  details form keeps the description and project (CQR-268). Rules are added and edited
  in a dialog, without leaving the flag page (CQR-269). The review shows what differs in
  color, with Publish in a second column (CQR-270). Test shows its results beside the
  attributes, and History lists revisions beside the recent changes (CQR-271)
- Done: the Dashboard milestone, squash-merged into `main` as PR #71 on 2026-12-18. It isn't in
  Linear. `/dashboard` shows one environment at a time, picked from cards with its flags on, its
  requests in 24 hours and a health chip. The chip reads Failing to admins when a webhook that hears it
  fails, No readers, Quiet after 24 hours without a request, or Healthy. Four tiles count
  its flags on, its requests with the share answered 304, its open streams and its open
  drafts. Its flags show their state there and how they differ elsewhere, with a switch
  for only those that differ. A chart draws its requests per hour in the browser's time
  zone. Who reads it lists its SDK connections and API keys with their requests and last
  request, marked amber after 7 silent days. Admins also see its webhooks, each with the
  status of its latest delivery. Payload requests and evaluations count per reader and hour
  in `reader_usage`, written from memory every 10 seconds. Each server process records its
  open streams per connection in `open_streams`. The
  [dashboard plan](./features/admin-ui/dashboard.md) holds the decisions and the as-built
  notes
- Done: the stress tests, squash-merged into `main` as PR #74 on 2026-12-24.
  `tests/concurrency.rs` sends requests at the same moment, and `tests/load/` puts a release build
  under load
- Done: fixes for what those tests found, CQR-273 to CQR-283, merged into `main` as ten PRs from
  #75 to #85 on 2026-12-25. They cover the seven bugs that simultaneous requests expose. The cache
  moved from PostgreSQL to Redis, and each process keeps the finished payload in memory. With 1,000
  flags one app holds 6,400 to 8,000 payload reads a second instead of 300, and 2,400 to 2,880
  evaluations instead of 130
- Done: the SDK payload compressed and served from memory, CQR-284 and CQR-285, squash-merged into
  `main` as PR #87 on 2026-12-25. With 1,000 flags it's 43 KB instead of 597 KB. A read runs no query and no Redis call, so apps keep
  getting their flags while PostgreSQL or Redis is down, and one app holds 12,800 reads a second. A
  change reaches every server within about a second
- In review, as PR #88: saved groups left out for an app that already has them, CQR-286. With 10,000
  UUIDs in a group, an app downloads 15 KB after a change to a flag instead of 225 KB
- Not implemented yet: the other 5 roadmap features
- Build status, 2026-12-26, on the branch of CQR-286: `npm run types:check`,
  `npm run check`, `npm test` (503 tests), `npm run build`, `cargo fmt --check`,
  `cargo clippy --all-targets` and `cargo test` (601 tests) all pass

## Document map

- [product.md](./product.md): what the service is, who uses it, the feature set, the
  domain glossary and the scope boundaries
- [architecture.md](./architecture.md): the stack, the repository layout, the request
  flow, auth, data and the quality gates
- [roadmap.md](./roadmap.md): the milestones, the foundation tickets and the risks
- [.cycles/README.md](./.cycles/README.md): the index of work cycles, one folder per
  Linear issue
- [features/admin-ui/README.md](./features/admin-ui/README.md): the web admin built on
  the Catalyst kit
- [features/admin-ui/redesign.md](./features/admin-ui/redesign.md): the plan behind
  CQR-263 to CQR-271
- [features/admin-ui/dashboard.md](./features/admin-ui/dashboard.md): the plan behind the
  dashboard, in two stages, with its as-built notes

## Sources

- The Linear project [rs-feature-flags](https://linear.app/cqr/project/rs-feature-flags-d369576b8d31)
  (P-CQR-5) holds the milestones and tickets.
- The [roadmap artifact](https://claude.ai/artifact/B4qHKE3Kie52DEvV7u8YVT) holds the 16
  features with an API sketch for each. It is private to the project owner.
- The [Catalyst integration plan](https://claude.ai/artifact/FRkUkSYTw1faLVqmVawSME)
  holds the seven-step UI setup behind CQR-196 to CQR-202.
- The [Targeting Rules spec](https://claude.ai/artifact/TN2CLni1EsfjpWFw6fdqoo) holds the
  models, the rule list and form, and the flag page view behind CQR-213 to CQR-219.
- The [Percentage Rollouts spec](https://claude.ai/artifact/9QpEGGhSsfEoDGLnrJS9GP)
  holds the rollout columns, the bucket hash with real buckets, the rule form and the
  flag page view behind CQR-220 to CQR-223.
- The [SDK Connections spec](https://claude.ai/artifact/X6zdPpjZAoaXRpZF5jkCaq) holds
  the `SdkConnection` model, the list and forms, the connection page and the payload
  behind CQR-224 to CQR-233.
- The [Evaluation API spec](https://claude.ai/artifact/LWvGkaUHB8PxsC1EMkZVkZ) holds the
  `ApiKey` model, the key list and forms, and `POST /api/evaluations` behind CQR-227,
  CQR-228 and CQR-232.
- The [Projects and Roles spec](https://claude.ai/artifact/YLTcGqkmvYqBpLJ4Pgn55f) holds
  the roles table, the users and invitations pages, projects and the flag page per role
  behind CQR-234 to CQR-243.
- The [Revisions and Audit Log spec](https://claude.ai/artifact/PckJDq6KoTzApU7QkXrinJ)
  holds the draft banner, the review page, the history and the audit log behind
  CQR-244 to CQR-249.
- The [Saved Groups spec](https://claude.ai/artifact/RxhCj8TiNhG1uKK5QC2d1P) holds the
  `saved_groups` table, the four group operators with test cases, the group pages, the
  rule form and the flag page behind CQR-250 to CQR-254.
- The [Attribute Schema spec](https://claude.ai/artifact/6y4dtg3gRzSoFdmPam8ogj) holds
  the `attributes` table, the operators each type allows, the attribute pages, the
  typed rule form and the flag page's Test attributes behind CQR-255 to CQR-258.
- The [Live Updates spec](https://claude.ai/artifact/Waj1swNp7u96QSXPgCmMmX) holds the
  webhook tables, how a publish reaches streams and receivers, the stream and delivery
  formats, the retry schedule and the webhook pages behind CQR-259 to CQR-262.
- The [Dashboard alternatives](https://claude.ai/artifact/WJhbemALDMaNY988MxXG1X) canvas
  holds seven dashboard designs, A to G. Board E is the one the dashboard plan builds. It is
  private to the project owner.

## Source of truth rules

- The checked-out repository is the source of truth for implemented behavior.
- Linear and the artifacts above are intent and roadmap inputs.
- When intent and code differ, this spec records both, plus the gap between them.
- Each doc marks its items as **implemented**, **intended** (specified in a cycle and in
  progress) or **planned** (on the roadmap, not specified yet).
