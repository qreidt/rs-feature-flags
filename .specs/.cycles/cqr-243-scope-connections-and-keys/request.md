# Request: Limit an SDK connection or API key to one project

|                  |                                                                                                                                                  |
|------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-243](https://linear.app/cqr/issue/CQR-243/limit-an-sdk-connection-or-api-key-to-one-project), team `CQR`, project "rs-feature-flags", milestone "v2 · Team features". Step 10 of 10 for feature 7, Projects and roles. Created 2026-12-07. |
| **Branch**       | `feat/scope-connections-and-keys`, cut from `feat/flags-in-projects` at `62e6bd6`. The PR targets that branch, stacked on #40. |
| **User framing** | Same request as [CQR-234](../cqr-234-add-a-role-to-every-user/request.md): one cycle per feature 7 ticket, a commit per task, and a PR against the previous ticket's branch. |
| **Type**         | Feature. Two migrations, a scoped payload and evaluation, two form fields, badges and a wider delete check. |
| **Size**         | Medium. The ticket estimates 4 hours.                                                                                                            |
| **Blocked by**   | [CQR-242](https://linear.app/cqr/issue/CQR-242/put-flags-in-projects-and-filter-the-flags-list), in review as PR #40.                           |
| **Blocks**       | Nothing. It is the last step of feature 7.                                                                                                       |
| **Refined**      | No question round. The ticket's decisions come with the feature's design page: https://claude.ai/artifact/YLTcGqkmvYqBpLJ4Pgn55f |

> This file records the brief **as received**. Record divergences during the build as
> as-built deltas in the cycle's spec files, not here.

## Goal

A web app that only uses checkout flags gets a smaller payload, and a backend's key
reads only its own team's flags.

## Decisions (from the ticket)

1. Forward migrations add a nullable `project_id` to `sdk_connections` and `api_keys`,
   foreign keys with no cascade. Null means every flag, as today.
2. The SDK connection and API key create forms get a Project select, "All projects"
   first. Like the environment, the project is fixed once created.
3. `flag_definitions::for_environment(environment, project)` loads only that project's
   flags when given one. A scoped payload or evaluation leaves out flags with no
   project.
4. The payload cache key gains the project:
   `sdk:payload:{environment_id}:{project_id or "all"}:{version}`. A flag moving
   between projects already bumps the version, since it's a `Flag` update.
5. The connection list, the connection page and the key list show a project badge
   next to the environment.
6. A project used by a connection or key can't be deleted either. `/projects` says what
   uses it.

Files from the ticket: two migrations, `sdk_connection.rs`, `api_key.rs` and
`project.rs`, `src/actions/flag_definitions.rs`, the `sdk_connections`,
`sdk_payloads`, `api_keys`, `evaluations` and `projects` handlers, the
`SdkConnections`, `ApiKeys` and `Projects/Index` pages, and `tests/sdk_payloads.rs`,
`tests/api_evaluations.rs` and `tests/projects.rs`.

## Acceptance criteria

- [ ] A scoped connection's payload has only its project's flags, and an unscoped one has every flag
- [ ] `POST /api/evaluations` with a scoped key returns only its project's flags
- [ ] Moving a flag to another project takes it out of the old project's payload on the next request
- [ ] Neither the connection's nor the key's project can change after create
- [ ] A project used by a connection or key can't be deleted, and `/projects` says what uses it
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark
- [ ] All seven gates pass
