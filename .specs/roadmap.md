# Roadmap spec

Snapshot date: 2026-12-17. The Linear project
[rs-feature-flags](https://linear.app/cqr/project/rs-feature-flags-d369576b8d31) (P-CQR-5)
has one milestone per phase. Technical tickets are created under a milestone when work on
that phase starts.

## Current maturity

The framework starter, plus the Catalyst kit's packages and components, Inertia links
for the kit, the Inter font, sign in and sign out, and the sidebar shell around a
dashboard behind auth. All seven foundation tickets are done and on `main`. Feature 1,
Feature flags, is done: its five stacked PRs are merged into `main`. Feature 2,
Environments, is done too, merged as PRs #6 to #10: the `environments` table (CQR-208),
the list and create form at `/environments` (CQR-209), edit and delete (CQR-210), a
switch per environment on each flag's page (CQR-211), and an Environments column in the
flags list (CQR-212). Feature 3, Targeting rules, is done too, merged as PRs #11 to
#17: the `targeting_rules` table and
`TargetingRule` model (CQR-213), `evaluate`, which decides what a user gets
(CQR-214), the rules on the flag page (CQR-215), the form to add one (CQR-216),
editing and deleting one (CQR-217), reordering them (CQR-218), and testing a user's
attributes on the flag page (CQR-219). Feature 4, Percentage rollouts, is done too, in
four stacked tickets, CQR-220 to CQR-223, merged as PRs #18 to #21: each targeting rule stores an
optional rollout percentage and the attribute that picks a user's bucket (CQR-220),
evaluation serves a rollout rule only to the users whose bucket falls inside it
(CQR-221), the rule form sets a rollout that the flag page shows (CQR-222), and each
rollout rule's percentage changes from the flag page on its own (CQR-223). Feature 5,
SDK connections, is done, in seven stacked tickets, CQR-224 to CQR-233, merged as PRs
#22 to #28: the `sdk_connections` table and `SdkConnection`
model, each connection with a generated public client key (CQR-224), and the list and
create form at `/sdk-connections`, with a key to copy and an example connection in the
seeder (CQR-225), and a page per connection with its key, renamed or deleted from its
edit form (CQR-226), and `GET /api/sdk/{client_key}`, which serves the environment's
flags as a cacheable payload, its URL on the connection page (CQR-229), cached on the
server until a flag, rule or environment changes (CQR-230), and the TypeScript SDK
package with an `evaluate` that agrees with the server's on every fixture case
(CQR-231), and its client, which loads the payload once and checks flags locally, with
a snippet on the connection page (CQR-233). Feature 6, Server-side evaluation API, is
done, in three stacked tickets, CQR-227, CQR-228 and CQR-232, squash-merged as PRs #29
to #31:
the `api_keys` table and `ApiKey` model, each key a hashed secret for one environment
(CQR-227), the list, create form and delete at `/api-keys`, where a new key's secret
shows once (CQR-228), and `POST /api/evaluations`, which takes a bearer key and a
user's attributes and returns every flag of the key's environment evaluated, with a
`curl` call to try it beside a new secret (CQR-232). That completes v1 · Core.

Feature 7, Projects and roles, is done, built in ten stacked tickets, CQR-234 to
CQR-243, and squash-merged into `main` as one PR, #42. Every user has a role, viewer, editor or
admin, which every page knows (CQR-234), and the server and the pages hold each role to
what it may change: viewers nothing, editors flags and connections, admins everything
(CQR-235), admins can protect an environment, `production` in the seeder, from
editors (CQR-236), admins manage users and their roles at `/users` (CQR-237),
admins invite people there with a one-time link (CQR-238), the invitee accepts it
by picking a name and a password (CQR-239), a flag may belong to a project, with
`checkout` seeded (CQR-240), admins manage projects at `/projects`, which everyone
reads (CQR-241), editors put flags in projects while anyone filters the flags list
by one (CQR-242), and an SDK connection or API key can be limited to one project's
flags (CQR-243). The ten stacked PRs were closed in favor of one, #42, for the whole
feature.

Feature 8, Revisions and audit log, is done, built in six stacked tickets, CQR-244 to
CQR-249, and squash-merged into `main` as PRs #43 to #48. Each flag's default value,
switches and rules belong to a numbered revision, and every read of live state goes
through the published one (CQR-244), and every change to a switch, rule, order,
rollout or default value waits in the flag's shared draft, which its page shows beside
the live revision and anyone who changes flags can discard (CQR-245), then review and
publish with a comment, admins alone for protected environments (CQR-246), and browse a
flag's history and restore a past revision as a new draft (CQR-247). Every admin
change records an audit event (CQR-248), which anyone reads at `/audit-log` and, for
one flag, on its page (CQR-249).

Feature 9, Saved groups, is done, built in five stacked tickets, CQR-250 to CQR-254,
and squash-merged into `main` as PRs #49 to #53. A saved group is a reusable list of IDs or set of conditions,
stored with `beta-testers` and `internal-staff` seeded (CQR-250), and managed at
`/saved-groups`, where each group shows the flags using it (CQR-251). Rules evaluate
the four group operators on the server, and payloads carry the groups they use
(CQR-252). The rule form picks a group, and the flag page names it (CQR-253). The
TypeScript SDK evaluates them too (CQR-254).

Feature 10, Attribute schema, is done, built in four stacked tickets, CQR-255 to
CQR-258, and squash-merged into `main` as PRs #54 to #57. An attribute declares a key apps send and its type, stored
with `id`, `email`, `country`, `plan` and `age` seeded (CQR-255). `/attributes` lists,
declares, edits, archives and deletes them, with each one's uses (CQR-256). Rules and
saved groups are built from them, by type, and checked against them (CQR-257). The
flag page's Test attributes fills a typed field per attribute, with Edit as JSON for the
rest (CQR-258).

Feature 11, Live updates, is done, built in four stacked tickets, CQR-259 to CQR-262,
and squash-merged into `main` as PRs #58 to #61. `GET /api/sdk/{client_key}/stream` sends the payload's ETag on
connect and a new one after each change in its environment, woken by one watcher per
server process, and the connection page shows its URL (CQR-259). The TypeScript SDK's
client, 0.3.0, takes `streaming: true`, refreshes when the stream's ETag differs from
the one it holds, and calls `subscribe` listeners when the flags changed (CQR-260).
Admins manage webhooks at `/webhooks`, each with an environment or all, its events,
an Enabled switch and an encrypted signing secret to copy or rotate (CQR-261).
Publishes and saved group changes reach them as signed, retried deliveries, listed on
the webhook's page beside Send test (CQR-262). That completes v2 · Team features.

The Redesign milestone came before Later · Experimentation and added no feature. Its
nine stacked tickets, CQR-263 to CQR-271, squash-merged into `main` as PRs #62 to #70 on
2026-12-17, give the admin a grouped sidebar with a top
bar, lists in cards, and a flag page split into Overview, Review, Test and History. The
[redesign plan](./features/admin-ui/redesign.md) holds the decisions. The sidebar is in
groups, and a top bar holds breadcrumbs and the account menu (CQR-263). The nine lists
apart from Flags sit in cards under a shared header (CQR-264). The flag list has a
search, a Drafts tab and a count of active rules (CQR-265). A flag's page is four tabs
under one header (CQR-266). Its Overview shows environments and rules as cards
(CQR-267). The default value changes there too (CQR-268). Rules are added and edited in
a dialog (CQR-269). The review shows what differs in color, with Publish in a second
column (CQR-270). Test shows its results beside the attributes, and History lists
revisions beside the recent changes (CQR-271).

The Dashboard milestone came next, also before Later · Experimentation. It added no
roadmap feature, and neither it nor its tickets exist in Linear. Its seven steps, built in the
cycle [`dashboard`](./.cycles/dashboard/), were squash-merged into `main` as PR #71 on 2026-12-18.
The dashboard is now board E of the
[Dashboard alternatives](https://claude.ai/artifact/WJhbemALDMaNY988MxXG1X) canvas. It shows one
environment at a time, picked from cards that show its flags on, its requests in 24 hours
and a health chip. Four tiles count its flags on, its requests, its open streams and its open
drafts. Its flags show how each one differs elsewhere, and a chart draws its requests per
hour. Side cards list its readers with their traffic and, for admins, its webhooks. Requests
count per SDK connection and API key in a `reader_usage` table, and open streams in an
`open_streams` table. The [dashboard plan](./features/admin-ui/dashboard.md) holds the
decisions and the as-built notes.

After it came work outside any milestone. The [stress tests](./.cycles/stress-tests/), merged as
PR #74, send requests at the same moment and load a release build. Ten PRs from #75 to #85, merged
on 2026-12-25, fix what they found, CQR-273 to CQR-283. PR #87, merged the same day,
compresses the SDK payload and serves it from memory, CQR-284 and CQR-285. PR #88, in
review, leaves saved groups out for an app that already has them, CQR-286.

## Milestones

| Milestone               | Features                                                                                                   | Status  |
|-------------------------|------------------------------------------------------------------------------------------------------------|---------|
| v1 · Core               | 1 Feature flags, 2 Environments, 3 Targeting rules, 4 Percentage rollouts, 5 SDK connections, 6 Server-side evaluation API | done |
| v2 · Team features      | 7 Projects and roles, 8 Revisions and audit log, 9 Saved groups, 10 Attribute schema, 11 Live updates      | done |
| Redesign                | No new feature: the admin's frame, lists and flag page                                                     | done, merged as PRs #62 to #70 |
| Dashboard               | No new feature: the dashboard, then usage tracking for its traffic                                         | done, merged as PR #71, not in Linear |
| Later · Experimentation | 12 A/B experiments, 13 Event ingestion, 14 Stats engine, 15 Scheduled and prerequisite rules, 16 Management API and stale flags | planned |

[product.md](./product.md) describes each feature.

## Foundation work in v1 · Core

The admin UI on the Catalyst kit, before any feature screen. The tickets are chained with
blockers in Linear.

| Ticket  | Step                                                        | Status                    |
|---------|-------------------------------------------------------------|---------------------------|
| CQR-196 | Add the Catalyst UI kit dependencies                        | done 2026-12-04, cycle `cqr-196-catalyst-ui-kit-dependencies` |
| CQR-197 | Copy the components into `resources/js/components/catalyst` | done 2026-12-04, in the CQR-196 cycle |
| CQR-198 | Route Catalyst links through Inertia                        | done 2026-12-04, cycle `cqr-198-route-catalyst-links-through-inertia` |
| CQR-199 | Switch the app font to Inter                                | done 2026-12-04, in the CQR-198 cycle |
| CQR-200 | Build the app shell layout with the Catalyst sidebar        | done 2026-12-05, cycle `cqr-200-build-the-app-shell-layout` |
| CQR-201 | Add sign in and sign out                                    | done 2026-12-04, cycle `cqr-201-add-sign-in-and-sign-out` |
| CQR-202 | Add a dashboard placeholder behind auth                     | done 2026-12-05, in the CQR-200 cycle |

## Feature 1 in v1 · Core

Feature 1, Feature flags. Each ticket blocks the next in Linear, and each branch is cut
from the one before it, so each PR targets the previous ticket's branch.

| Ticket  | Step                               | Status                    |
|---------|------------------------------------|---------------------------|
| CQR-203 | Add the flags table and Flag model | done 2026-12-05, cycle `cqr-203-add-the-flags-table-and-flag-model` |
| CQR-204 | List flags at `/flags`             | done 2026-12-05, cycle `cqr-204-list-flags` |
| CQR-205 | Show a flag at `/flags/{key}`      | done 2026-12-05, cycle `cqr-205-show-a-flag` |
| CQR-206 | Create a flag                      | done 2026-12-05, cycle `cqr-206-create-a-flag` |
| CQR-207 | Edit and delete a flag             | done 2026-12-05, cycle `cqr-207-edit-and-delete-a-flag` |

## Feature 2 in v1 · Core

Feature 2, Environments. The same chain as feature 1: each ticket blocks the next in
Linear, and each PR targets the previous ticket's branch.

| Ticket  | Step                                              | Status                    |
|---------|---------------------------------------------------|---------------------------|
| CQR-208 | Add the environments table and Environment model  | done 2026-12-05, merged as PR #6, cycle `cqr-208-add-the-environments-table-and-environment-model` |
| CQR-209 | List and create environments at `/environments`   | done 2026-12-05, merged as PR #7, cycle `cqr-209-list-and-create-environments` |
| CQR-210 | Edit and delete an environment                    | done 2026-12-05, merged as PR #8, cycle `cqr-210-edit-and-delete-an-environment` |
| CQR-211 | Turn a flag on or off per environment             | done 2026-12-05, merged as PR #9, cycle `cqr-211-turn-a-flag-on-or-off-per-environment` |
| CQR-212 | Show each flag's environments in the flags list   | done 2026-12-05, merged as PR #10, cycle `cqr-212-show-environments-in-the-flags-list` |

## Feature 3 in v1 · Core

Feature 3, Targeting rules. The same chain again: each ticket blocks the next in Linear,
and each PR targets the previous ticket's branch, the first one `main`. The
[Targeting Rules spec](https://claude.ai/artifact/TN2CLni1EsfjpWFw6fdqoo) sketches the
models, the rule form and the flag page.

| Ticket  | Step                                              | Status                    |
|---------|---------------------------------------------------|---------------------------|
| CQR-213 | Add the targeting_rules table and TargetingRule model | done 2026-12-05, merged as PR #11, cycle `cqr-213-add-the-targeting-rules-table-and-targeting-rule-model` |
| CQR-214 | Evaluate a flag for a user's attributes           | done 2026-12-05, merged as PR #12, cycle `cqr-214-evaluate-a-flag-for-a-users-attributes` |
| CQR-215 | Show each environment's rules on the flag page    | done 2026-12-05, merged as PR #13, cycle `cqr-215-show-each-environments-rules-on-the-flag-page` |
| CQR-216 | Add a targeting rule                              | done 2026-12-05, merged as PR #14, cycle `cqr-216-add-a-targeting-rule` |
| CQR-217 | Edit and delete a targeting rule                  | done 2026-12-05, merged as PR #15, cycle `cqr-217-edit-and-delete-a-targeting-rule` |
| CQR-218 | Reorder targeting rules                           | done 2026-12-05, merged as PR #16, cycle `cqr-218-reorder-targeting-rules` |
| CQR-219 | Test attributes on the flag page                  | done 2026-12-05, merged as PR #17, cycle `cqr-219-test-attributes-on-the-flag-page` |

## Feature 4 in v1 · Core

Feature 4, Percentage rollouts. The same stacked chain, the first PR against `main`. The
[Percentage Rollouts spec](https://claude.ai/artifact/9QpEGGhSsfEoDGLnrJS9GP) sketches
the columns, the bucket hash with real buckets, the rule form and the flag page.

| Ticket  | Step                                              | Status                    |
|---------|---------------------------------------------------|---------------------------|
| CQR-220 | Add rollout columns to targeting_rules            | done, merged as PR #18, cycle `cqr-220-add-rollout-columns-to-targeting-rules` |
| CQR-221 | Bucket users into rollouts during evaluation      | done, merged as PR #19, cycle `cqr-221-bucket-users-into-rollouts-during-evaluation` |
| CQR-222 | Set a rollout in the rule form                    | done, merged as PR #20, cycle `cqr-222-set-a-rollout-in-the-rule-form` |
| CQR-223 | Change a rollout's percentage from the flag page  | done, merged as PR #21, cycle `cqr-223-change-a-rollouts-percentage-from-the-flag-page` |

## Feature 5 in v1 · Core

Feature 5, SDK connections. The same stacked chain, the first PR against feature 4's
last branch, `feat/change-a-rollouts-percentage-from-the-flag-page`, so the stack stays
one line. CQR-229 also waits on CQR-221's `FlagDefinition`. The
[SDK Connections spec](https://claude.ai/artifact/X6zdPpjZAoaXRpZF5jkCaq) sketches the
model, the list and forms, the connection page and the payload.

| Ticket  | Step                                                     | Status                    |
|---------|----------------------------------------------------------|---------------------------|
| CQR-224 | Add the sdk_connections table and SdkConnection model    | done, merged as PR #22, cycle `cqr-224-add-the-sdk-connections-table-and-sdk-connection-model` |
| CQR-225 | List and create SDK connections at `/sdk-connections`    | done, merged as PR #23, cycle `cqr-225-list-and-create-sdk-connections` |
| CQR-226 | Show, rename and delete an SDK connection                | done, merged as PR #24, cycle `cqr-226-show-rename-and-delete-an-sdk-connection` |
| CQR-229 | Serve an environment's flags at `GET /api/sdk/{client_key}` | done, merged as PR #25, cycle `cqr-229-serve-an-environments-flags-at-the-sdk-endpoint` |
| CQR-230 | Cache the SDK payload until a flag changes               | done, merged as PR #26, cycle `cqr-230-cache-the-sdk-payload-until-a-flag-changes` |
| CQR-231 | Port evaluate to the TypeScript SDK                      | done, merged as PR #27, cycle `cqr-231-port-evaluate-to-the-typescript-sdk` |
| CQR-233 | Load flags in the SDK client                             | done, merged as PR #28, cycle `cqr-233-load-flags-in-the-sdk-client` |

## Feature 6 in v1 · Core

Feature 6, Server-side evaluation API. The same stacked chain, the first PR against
feature 5's last branch, `feat/load-flags-in-the-sdk-client`, so the stack stays one
line. CQR-232 also reuses CQR-229's `flag_definitions::for_environment`. The
[Evaluation API spec](https://claude.ai/artifact/LWvGkaUHB8PxsC1EMkZVkZ) sketches the
model, the key list and forms, and the endpoint.

| Ticket  | Step                                                     | Status                    |
|---------|----------------------------------------------------------|---------------------------|
| CQR-227 | Add the api_keys table and ApiKey model                  | done, merged as PR #29, cycle `cqr-227-add-the-api-keys-table-and-api-key-model` |
| CQR-228 | List, create and delete API keys at `/api-keys`          | done, merged as PR #30, cycle `cqr-228-list-create-and-delete-api-keys` |
| CQR-232 | Evaluate every flag at `POST /api/evaluations`           | done, merged as PR #31, cycle `cqr-232-evaluate-every-flag-at-post-api-evaluations` |

## Feature 7 in v2 · Team features

Feature 7, Projects and roles. Ten stacked tickets, each PR against the previous
ticket's branch, the first against `main`. On 2026-12-10 the ten PRs were closed in
favor of one, #42, `feat/projects-and-roles` into `main`. Feature 8 waits on two of them: CQR-245 on
CQR-236, and CQR-248 on CQR-243. The
[Projects and Roles spec](https://claude.ai/artifact/YLTcGqkmvYqBpLJ4Pgn55f) sketches
the roles table, the users and invitations pages, projects and the flag page per role.

| Ticket  | Step                                                     | Status                    |
|---------|----------------------------------------------------------|---------------------------|
| CQR-234 | Add a role to every user                                 | done, merged in #42, was PR #32, cycle `cqr-234-add-a-role-to-every-user` |
| CQR-235 | Make viewers read-only                                   | done, merged in #42, was PR #33, cycle `cqr-235-make-viewers-read-only` |
| CQR-236 | Protect production from editors                          | done, merged in #42, was PR #34, cycle `cqr-236-protect-production-from-editors` |
| CQR-237 | Manage users at `/users`                                 | done, merged in #42, was PR #35, cycle `cqr-237-manage-users` |
| CQR-238 | Invite a user from `/users`                              | done, merged in #42, was PR #36, cycle `cqr-238-invite-a-user` |
| CQR-239 | Accept an invitation and set a password                  | done, merged in #42, was PR #37, cycle `cqr-239-accept-an-invitation` |
| CQR-240 | Add the projects table and Project model                 | done, merged in #42, was PR #38, cycle `cqr-240-add-the-projects-table` |
| CQR-241 | List, create, edit and delete projects at `/projects`    | done, merged in #42, was PR #39, cycle `cqr-241-manage-projects` |
| CQR-242 | Put flags in projects and filter the flags list          | done, merged in #42, was PR #40, cycle `cqr-242-flags-in-projects` |
| CQR-243 | Limit an SDK connection or API key to one project        | done, merged in #42, was PR #41, cycle `cqr-243-scope-connections-and-keys` |

## Feature 8 in v2 · Team features

Feature 8, Revisions and audit log. Six stacked tickets, each PR against the previous
ticket's branch, the first against `feat/projects-and-roles` while feature 7 was
unmerged. The [Revisions and Audit Log spec](https://claude.ai/artifact/PckJDq6KoTzApU7QkXrinJ)
sketches the draft banner, the review page, the history and the audit log.

| Ticket  | Step                                                     | Status                    |
|---------|----------------------------------------------------------|---------------------------|
| CQR-244 | Add flag revisions and read live state from the published one | done, merged as PR #43, cycle `cqr-244-add-flag-revisions` |
| CQR-245 | Send every flag change to a draft                        | done, merged as PR #44, cycle `cqr-245-send-changes-to-drafts` |
| CQR-246 | Review and publish a draft                               | done, merged as PR #45, cycle `cqr-246-review-and-publish` |
| CQR-247 | Browse past revisions and restore one                    | done, merged as PR #46, cycle `cqr-247-history-and-restore` |
| CQR-248 | Record every admin change in an audit log                | done, merged as PR #47, cycle `cqr-248-record-audit-events` |
| CQR-249 | Show the audit log at `/audit-log`                       | done, merged as PR #48, cycle `cqr-249-audit-log-page` |

## Feature 9 in v2 · Team features

Feature 9, Saved groups. Five stacked tickets, each PR against the previous ticket's
branch, the first against `main`. CQR-251 also waited on feature 8's CQR-249, merged.
The [Saved Groups spec](https://claude.ai/artifact/RxhCj8TiNhG1uKK5QC2d1P) sketches the
table, the four group operators with test cases, the group pages, the rule form and the
flag page.

| Ticket  | Step                                                     | Status                    |
|---------|----------------------------------------------------------|---------------------------|
| CQR-250 | Add the saved_groups table and SavedGroup model          | done, merged as PR #49, cycle `cqr-250-add-the-saved-groups-table` |
| CQR-251 | List, create, edit and delete saved groups at `/saved-groups` | done, merged as PR #50, cycle `cqr-251-manage-saved-groups` |
| CQR-252 | Evaluate rules that use saved groups                     | done, merged as PR #51, cycle `cqr-252-evaluate-saved-groups` |
| CQR-253 | Use saved groups in the rule form and on the flag page   | done, merged as PR #52, cycle `cqr-253-use-saved-groups-in-rules` |
| CQR-254 | Port saved groups to the TypeScript SDK                  | done, merged as PR #53, cycle `cqr-254-evaluate-saved-groups-in-the-sdk` |

## Feature 10 in v2 · Team features

Feature 10, Attribute schema. Four stacked tickets, each PR against the previous
ticket's branch, the first against `main`. CQR-256 and CQR-257 also waited on feature
9's CQR-251 and CQR-253, merged. The
[Attribute Schema spec](https://claude.ai/artifact/6y4dtg3gRzSoFdmPam8ogj) sketches the
table, the operators each type allows, the attribute pages, the typed rule form and the
flag page.

| Ticket  | Step                                                     | Status                    |
|---------|----------------------------------------------------------|---------------------------|
| CQR-255 | Add the attributes table and Attribute model             | done, merged as PR #54, cycle `cqr-255-add-the-attributes-table` |
| CQR-256 | List, create, edit and archive attributes at `/attributes` | done, merged as PR #55, cycle `cqr-256-manage-attributes` |
| CQR-257 | Build rules from the attribute schema                    | done, merged as PR #56, cycle `cqr-257-build-rules-from-attributes` |
| CQR-258 | Fill Test attributes from the schema                     | done, merged as PR #57, cycle `cqr-258-fill-test-attributes` |

## Feature 11 in v2 · Team features

Feature 11, Live updates. Four stacked tickets, each PR against the previous ticket's
branch, the first against `main`. CQR-259 and CQR-260 also waited on feature 9's
CQR-252 and CQR-254, merged. The
[Live Updates spec](https://claude.ai/artifact/Waj1swNp7u96QSXPgCmMmX) sketches the
webhook tables, how a publish travels, the stream and delivery formats, the retry
schedule and the webhook pages.

| Ticket  | Step                                                     | Status                    |
|---------|----------------------------------------------------------|---------------------------|
| CQR-259 | Stream payload changes at `GET /api/sdk/{client_key}/stream` | done, merged as PR #58, cycle `cqr-259-stream-payload-changes` |
| CQR-260 | Subscribe to changes in the SDK client                   | done, merged as PR #59, cycle `cqr-260-sdk-subscribe-to-changes` |
| CQR-261 | Add webhooks at `/webhooks`                              | done, merged as PR #60, cycle `cqr-261-add-webhooks` |
| CQR-262 | Deliver webhooks with signatures and retries             | done, merged as PR #61, cycle `cqr-262-deliver-webhooks` |

## Redesign

Nine stacked tickets, each PR against the previous ticket's branch, the first against
`main`, all squash-merged into `main` on 2026-12-17. The [canvas](https://claude.ai/artifact/HYtN72hrc6KBjAqiaWQtp2) sketches the
pages, and the [redesign plan](./features/admin-ui/redesign.md) holds the decisions.

| Ticket  | Step                                                     | Status                    |
|---------|----------------------------------------------------------|---------------------------|
| CQR-263 | Group the sidebar and add a top bar                      | done, merged as PR #62, cycle `cqr-263-group-the-sidebar-and-add-a-top-bar` |
| CQR-264 | Put every list in a card                                 | done, merged as PR #63, cycle `cqr-264-put-every-list-in-a-card` |
| CQR-265 | Search flags and list the ones with drafts               | done, merged as PR #64, cycle `cqr-265-search-flags-and-list-drafts` |
| CQR-266 | Give the flag page four tabs                             | done, merged as PR #65, cycle `cqr-266-give-the-flag-page-four-tabs` |
| CQR-267 | Show environments and rules as cards                     | done, merged as PR #66, cycle `cqr-267-show-environments-and-rules-as-cards` |
| CQR-268 | Change the default value from the flag page              | done, merged as PR #67, cycle `cqr-268-change-the-default-value-from-the-flag-page` |
| CQR-269 | Add and edit rules in a dialog                           | done, merged as PR #68, cycle `cqr-269-add-and-edit-rules-in-a-dialog` |
| CQR-270 | Review a draft in two columns                            | done, merged as PR #69, cycle `cqr-270-review-a-draft-in-two-columns` |
| CQR-271 | Lay out Test and History                                 | done, merged as PR #70, cycle `cqr-271-lay-out-test-and-history` |

## Dashboard

One cycle, [`dashboard`](./.cycles/dashboard/), on `feat/dashboard`, cut from `main` at
`39a7d79`, with a commit per step, squash-merged as PR #71 on 2026-12-18. The milestone and its
tickets don't exist in Linear, so the steps keep the
[dashboard plan](./features/admin-ui/dashboard.md)'s names.

| Step | Goal                                   | Status |
|------|----------------------------------------|--------|
| D1   | Pick an environment and list its flags | built  |
| D2   | Add the summary tiles                  | built  |
| D3   | List who reads the environment         | built  |
| D4   | Show the environment's webhooks        | built  |
| D5   | Count requests per reader              | built  |
| D6   | Count open streams                     | built  |
| D7   | Show traffic on the dashboard          | built  |

## Roadmap risks

- **Experimentation is the hardest phase.** The statistics and the event volume are why
  it waits until flags work end to end.
- **`laravel-rust` is at 0.5.0.** Framework APIs can change between minor releases. The
  repo's `upgrading-laravel-rust` skill covers upgrades.

Closed: **`motion` 15 at runtime.** CQR-200 showed the sidebar's indicator draws, and
CQR-204's browser check saw it slide between Dashboard and Flags with no errors. No
fallback to `motion@^12` is needed.
