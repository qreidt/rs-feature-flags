# Product spec

## Product identity

`rs-feature-flags` is a self-hosted feature flag and experimentation service, in the
spirit of GrowthBook. Teams create flags in a web admin, target them at users, roll them
out by percentage, and read them from their own applications through an SDK or a
server-side API. A later phase adds A/B experiments with results computed in-house.

## Who uses it

- **Admins.** Engineers and product people who manage flags in the web admin. In v1 every
  signed-in user is an admin. Roles arrive in v2.
- **Applications.** Client apps that read a cached flag payload and evaluate it locally
  through the SDK, and backends that ask the server-side evaluation API for values.

## Design rules

- **Evaluation is deterministic.** The same user, flag and environment always get the
  same value. Percentage rollouts hash the user ID with the flag key, so widening a
  rollout keeps everyone already in it.
- **Environments never share config.** Each flag has its own state and rules per
  environment.
- **Reads are cheap.** SDKs fetch one cached payload per environment and evaluate locally,
  with no network call per flag check.

## Feature set

Features 1 to 11 are **implemented** and merged (CQR-203 to CQR-262). The other 5 are
**planned**. They are grouped into the milestones of the Linear project, and [roadmap.md](./roadmap.md) tracks their status.

### v1 · Core

1. **Feature flags.** Each flag has a type (boolean, string, number or JSON), a key, a
   description and a default value. Admins list, create, read, edit and delete flags
   at `/flags`. Key and type are fixed once a flag exists, and delete is permanent. The
   description and project save at once, and a new default value goes to a draft, from the
   flag page (CQR-268).
   The list counts each flag's active rules, searches by key and has a tab for the flags
   with an open draft (CQR-265).
2. **Environments.** Each flag has its own on/off state and rules in every environment.
   Admins list, create, edit and delete environments at `/environments` (CQR-209 and
   CQR-210), and flip a flag on or off per environment on its page (CQR-211). A flag
   starts off everywhere. Off means apps get no value for it there and use their own
   default. Rules per environment come with feature 3.
3. **Targeting rules.** Ordered rules return a specific value when user attributes match
   conditions like `country = "BR"`. Each rule belongs to one flag in one environment and
   holds a list of conditions, all of which must match, and the value to serve (CQR-213).
   Rules run in position order and the first match wins. A flag that is off in an
   environment serves nothing there, whatever its rules say. One function, `evaluate`,
   makes that decision for the admin, the SDK and the API (CQR-214). The flag page
   lists each environment's rules as cards, in a tab per environment (CQR-215, CQR-267), and
   "Add rule" opens a form that adds one at the end of that environment's list (CQR-216).
   Adding a rule never turns a flag on. Each rule's "Edit" opens the same form filled
   in, where it can be changed in place or deleted (CQR-217). Move up and Move down
   swap a rule with its neighbor, so a narrow rule can run before a broad one
   (CQR-218). "Test attributes", a tab of the flag page, takes a user's attributes as JSON and
   shows what each environment serves them, and why: off, a numbered rule or the
   default value. Nothing is saved, and the attributes stay out of URLs and logs
   (CQR-219). Conditions compare
   text, and the four numeric operators compare numbers. A missing attribute fails
   every condition, so a rule never targets a user the app didn't describe.
4. **Percentage rollouts.** A hash of the user ID and flag key puts each user in a stable
   bucket. A rollout is part of a targeting rule: of the users who match its conditions,
   only the given percentage gets its value, and the rest move on to the next rule.
   Each rule stores an optional percentage from 0 to 100 and the attribute that picks a
   user's bucket, `id` by default, so a rule can keep a whole account together by
   `account_id` (CQR-220). Evaluation serves a rollout rule to a user whose bucket is
   below the percentage times 100, so 25% serves buckets 0 to 2,499, and a user without
   the hash attribute is never in (CQR-221). The rule form sets a rollout with a
   switch, a percentage and the attribute to bucket by, and the rule's card on the
   flag page reads "25% of users by `id`" beside a bar (CQR-222).
   Each rollout rule on the flag page has its own percentage field and Save to draft, so the
   release loop of 5%, 25% and 100% never opens the rule form (CQR-223).
5. **SDK connections.** A client key per environment returns a cached JSON payload of all
   flags, evaluated locally by a TypeScript SDK. An SDK connection names one app and
   belongs to one environment, and gets its client key, `sdk-` and 16 letters and
   digits, when it's created. Several connections can read one environment, such as a
   web app and a mobile app on `production`. The key and the environment never change:
   replacing a key means a new connection. Deleting an environment deletes its
   connections (CQR-224). Admins list connections at `/sdk-connections`, each with its
   environment and a key to copy, and create one from a name and an environment. The
   key is generated, never typed. The seeder adds "Example web app" on `development`
   (CQR-225). Each connection has a page with its key and a note that the key is
   public, where it can be renamed or deleted. Deleting one stops every app using its
   key (CQR-226). An app fetches `GET /api/sdk/{client_key}` with no sign-in and gets
   its environment's payload: every flag by key, on or off, with its default value and
   rules in order. Off flags carry no rules. Responses may be cached for 30 seconds, and
   an unchanged payload answers 304. The connection page shows this URL to copy
   (CQR-229). The server builds each environment's payload once and keeps it until a
   flag, rule or environment changes, so a poll no longer loads every flag (CQR-230).
   Apps that accept gzip get it compressed, in the load tests to a fourteenth of its size
   (CQR-284). Each server answers from its own memory, also while PostgreSQL or Redis is
   down, and looks for changes once a second. So a change, or a deleted client key, takes
   about a second to reach every server (CQR-285). An app that already has the saved groups
   gets only the flags, until one of the groups changes (CQR-286).
   The TypeScript SDK, `@rs-feature-flags/sdk` in `sdk/`, evaluates a payload's flag
   exactly as the server does, checked against the same fixtures. It has no
   dependencies and isn't on npm yet: apps install the folder or a packed tarball
   (CQR-231). Its client loads the payload once with `createClient` and `load()`, then
   answers `isOn`, `getValue` and `evaluate` with no request per check. An unknown key
   is `unknown`, and off or unknown flags fall back to the app's own default.
   `refresh()` fetches again, keeping the last payload if it fails. The connection page
   shows the snippet to paste, with its key and the app's URL (CQR-233).
6. **Server-side evaluation API.** An endpoint behind a secret key takes user attributes
   and returns every flag's evaluated value. An API key belongs to one environment, so
   a backend that reads staging and production holds two. Its secret is `sk_` and 40
   letters and digits. The server shows it once, when the key is issued, and keeps only
   a hash of it and its first 8 characters, so a database leak gives away no live key.
   Deleting a key revokes it, and deleting an environment deletes its keys (CQR-227).
   Admins list keys at `/api-keys`, newest first, each with its environment and
   prefix, and issue one from a name and an environment. The list then shows the full
   secret once, with Copy, and never again. Delete asks first, names the environment,
   and works at once. There's no edit: renaming or moving a key means issuing another
   (CQR-228). A backend sends `POST /api/evaluations` with `Authorization: Bearer` and
   the secret, and optional `{"attributes": {...}}`, and gets
   `{"environment", "features"}`: every flag of the key's environment by key, each a
   value and a reason, and a rule's id when a rule served it. It's the same answer the
   flag page's "Test attributes" gives. A missing, wrong or deleted key gets a JSON 401.
   During a peak, the requests past what the app can run at once get a 503 and can try
   again a second later (CQR-280).
   Nothing is stored. The callout that shows a new secret also shows a `curl` call to
   try it (CQR-232).

### v2 · Team features

7. **Projects and roles.** Flags are grouped by project, and roles (viewer, editor,
   admin) control who can change production. In progress: every user has a role, and
   every page knows it (CQR-234). Users from before roles are admins, and a user created
   without a role is a viewer. Viewers read everything and change nothing, editors
   change flags, rules and SDK connections, and only admins change environments and API
   keys. The server refuses a write the role doesn't allow, and pages hide its buttons
   (CQR-235). An admin can mark an environment protected, and then only admins change a
   flag's switch, rules, order or rollouts there. The seeder protects `production`
   (CQR-236). Admins see everyone at `/users`, change a role from a select, and remove
   a user, who is signed out on their next request. Nobody changes their own role or
   removes themself, and there is always an admin left (CQR-237). An admin invites
   someone with an email and a role and gets a link to send them, shown once and good
   for 7 days; pending invitations list under the users, where an admin revokes them
   (CQR-238). The invitee opens the link, picks a name and a password, and lands on
   the dashboard with the invited role. A link works once (CQR-239). Flags can belong
   to a project, such as checkout, which the seed data starts with (CQR-240).
   Everyone sees the projects at `/projects` with how many flags each holds, and
   admins create, rename and delete them; a project still holding flags can't be
   deleted (CQR-241). Editors put a flag in a project when they create or edit it,
   and anyone narrows the flags list to one project, or to the flags in none, with a
   link they can share (CQR-242). An SDK connection or API key can be limited to one
   project when it's created, so that app sees only that project's flags; a project
   an app or backend still reads can't be deleted (CQR-243).
8. **Revisions and audit log.** Every change starts as a draft you review and publish,
   with a history you can compare and roll back. So far each flag's default value,
   switches and rules belong to a numbered revision, and apps and the admin read the
   published one; every flag starts at revision 1 (CQR-244). A change to a switch, a
   rule, its order or rollout, or the default value now waits in the flag's one shared
   draft, shown on its page under a banner that opens its review, until someone
   discards it; editors may draft changes to a protected environment too (CQR-245).
   Anyone reads a draft's review, environment by environment; editors publish it with a
   comment, unless it reaches a protected environment, which takes an admin, and the
   payload has it within about a second (CQR-246 and CQR-285). Every flag's revisions are
   listed newest first with who, when, the comment and a one-line summary; a past
   revision reads against the one before it, and an editor can restore it as a new draft
   to review (CQR-247). Every admin change, from a flag's draft to a role, records who
   made it, to what and when, with what changed and never a secret (CQR-248). Anyone
   signed in reads them at `/audit-log` as sentences, newest first, filtered by person,
   kind of subject or flag, and each flag's page shows its last five (CQR-249).
9. **Saved groups.** Reusable lists of IDs or conditions that any rule can use. So far
   a group is stored as a list of IDs on one attribute or as a set of conditions, with
   `beta-testers` and `internal-staff` seeded (CQR-250). Editors keep them at
   `/saved-groups`: an ID box that trims and drops repeats up to 10,000, or the rule
   form's condition editor, with "Used by" listing the flags whose live or draft rules
   name a group, which can't be deleted until they're gone (CQR-251). Rules evaluate
   `in_group`, `not_in_group`, `matches_group` and `not_matches_group`, and payloads,
   the evaluations API and Test attributes carry the groups their live rules use
   (CQR-252). The rule form offers them with a select of groups of the right kind, and
   the flag page reads "If `id` is in group Beta testers (5 IDs)", linked (CQR-253).
   The TypeScript SDK evaluates them from the payload's groups, as the server does
   (CQR-254).
10. **Attribute schema.** Declared attributes and types, so the rule builder offers only
    valid fields and operators. So far an attribute is stored with its key, a type of
    `string`, `number`, `boolean` or `enum` with its values, a description, and whether
    it identifies a user or is archived, with `id`, `email`, `country`, `plan` and `age`
    seeded (CQR-255). `/attributes` lists them with how many rules and saved groups use
    each, and editors declare, edit, archive, unarchive and delete them; the key and
    type are fixed once declared, and an attribute in use can only be archived
    (CQR-256). Once one is declared, the rule and saved group forms pick from the
    unarchived attributes, offer only the operators and values each type allows, and
    split rollouts and back ID groups by identifiers only; the server checks the same,
    and the flag page notes a rule on an attribute outside the schema (CQR-257).
    The flag page's Test attributes becomes a typed field per attribute, sending only
    the filled ones, with Edit as JSON for keys the schema lacks (CQR-258).
11. **Live updates.** SDKs receive changes within seconds over server-sent events, and
    webhooks notify other systems. Each SDK connection has a stream, its URL on the
    connection page, that sends the payload's ETag when an app connects and a new one
    within about a second of a change that reaches its environment; a change elsewhere
    sends nothing (CQR-259). The TypeScript SDK picks it up with one option,
    `streaming: true`, refetching the flags and calling the app's `subscribe` listeners
    within seconds of a publish (CQR-260). Admins register webhooks at `/webhooks`:
    a URL, one environment or all, the events it hears, and a signing secret to give
    the receiver, which they can rotate (CQR-261). Each publish then posts what
    changed in each environment it reaches, and each saved group change posts the
    group, signed so the receiver can check it and retried for about two and a half
    hours; the webhook's page shows the attempts and sends a test (CQR-262).

### Later · Experimentation

12. **A/B experiments.** A rule splits users across weighted variations and calls a
    tracking callback on assignment.
13. **Event ingestion.** An endpoint collects exposure and conversion events, so results
    need no external data warehouse.
14. **Stats engine.** Metrics per variation with confidence intervals.
15. **Scheduled and prerequisite rules.** A rule turns on at a set time, or only when
    another flag is on.
16. **Management API and stale flags.** A REST API with secret keys, plus a report of
    flags nobody has changed or evaluated in 30 days.

## Domain glossary

- **Flag:** a named switch with a typed value. Identified by its **key**, such as
  `checkout-redesign`.
- **Default value:** what a flag returns when no rule matches.
- **Environment:** an isolated copy of every flag's state and rules, such as development,
  staging or production. A **protected** environment's flags change only by an admin.
- **Attribute:** a fact about the user that the app sends for evaluation, such as `id`,
  `country` or `plan`.
- **Rule:** an ordered list of conditions on attributes, all of which must match, with
  the value to return when they do. Also called a **targeting rule**.
- **Evaluation:** the value a user gets for a flag in one environment, and why: the flag
  is off, a rule matched, or the default applied.
- **Rollout:** a rule that serves its value to a percentage of the users it matches.
- **Bucket:** the stable number from 0 to 9,999 that a user's hash falls into for a
  flag. A rollout at 25% serves buckets 0 to 2,499, so widening it keeps everyone
  already in.
- **Hash attribute:** the attribute whose value picks a user's bucket, `id` by default.
- **SDK connection:** one app that reads one environment's flags, with its own client
  key.
- **Client key:** the public key an SDK uses to fetch one environment's payload, `sdk-`
  and 16 letters and digits. It ships in app code, so it reads flags and nothing else.
- **Payload:** what `GET /api/sdk/{client_key}` serves, the environment's key and every
  flag's definition, which an SDK evaluates locally.
- **Secret key:** the private key a backend uses for the evaluation API or the management
  API.
- **API key:** a backend's secret key for one environment's evaluations, `sk_` and 40
  letters and digits. The server stores its SHA-256 hash and its **prefix**, the first
  8 characters, never the secret itself.
- **Role:** what a user may do. A **viewer** reads, an **editor** also changes flags and
  SDK connections, and an **admin** also runs environments, API keys and users.
- **Saved group:** a reusable list of IDs or conditions.
- **Webhook:** a URL the server posts to when an event it hears happens, such as
  `flags.published`. Its **signing secret**, `whsec_` and 32 letters and digits, lets
  the receiver check that a delivery came from this server. A **delivery** is one
  attempt to post an event, kept with its status or error.
- **Reader:** an SDK connection or an API key, the two ways an app or backend reads an
  environment's flags. The dashboard counts each reader's requests per hour and shows its
  last request.
- **Revision:** a versioned set of changes to a flag, drafted then published.
- **Experiment:** a rule that splits users across **variations** and records which one
  each user saw, an **exposure**.

## Scope boundaries

### In scope for v1

- Features 1 to 6.
- The web admin: sign in, sign out, a dashboard and the screens for features 1 to 6.
- One admin role. Every signed-in user can change everything.

### Out of scope for v1

- Features 7 to 16.
- Public sign-up. Users come from the database seeder, for local development. Creating
  users in production is not specified yet.
- Multiple organizations or tenants.
- Translations. The admin is English only.

## Success criteria for v1

- An admin signs in, creates a typed flag, and sets it on or off per environment.
- The admin adds targeting rules and a percentage rollout to a flag.
- A client app reads the flag through the SDK payload and gets the same value the admin
  expects for a given user.
- A backend reads the same value through the server-side evaluation API.
