# Request: Build the dashboard

|                  |                                                                                          |
|------------------|------------------------------------------------------------------------------------------|
| **Source**       | No Linear issue yet. Project "rs-feature-flags", for a Dashboard milestone that doesn't exist yet. Asked for, designed and planned on 2026-12-17. |
| **Branch**       | `feat/dashboard`, cut from `main` at `39a7d79`. The PR targets `main`.                    |
| **User framing** | "Based on what we currently have in the system, I want you to desing the dashboard. Give me multiple alternatives. Some extra features may be planned so the dashboard carries meaningull data". After two rounds on the canvas, "Lets go with E. I liked this one the best". Then "Write the plan", and "commit the changes and write a cycle with request, plan and tasks for it". |
| **Type**         | Feature. The dashboard's handler and page, then two tables, a middleware, two ticks and a daily task that count usage. |
| **Size**         | Large. Seven steps in two stages.                                                        |
| **Blocked by**   | Nothing.                                                                                 |
| **Blocks**       | Nothing.                                                                                 |
| **Refined**      | No question round. The decisions are in [the dashboard plan](../../features/admin-ui/dashboard.md). They come from board E of the [Dashboard alternatives](https://claude.ai/artifact/WJhbemALDMaNY988MxXG1X) canvas, which the user chose over boards A to D and F to G. |

> This file records the brief **as received**.

## Goal

The dashboard shows one environment at a time. It says what is live there, how that differs
in the other environments, which drafts would change it, who reads it and whether its webhooks
deliver. The second stage adds its traffic.

## Decisions

- `/dashboard?environment=<key>` picks the environment. Without one, or with an unknown key,
  the dashboard opens the first protected environment, else the first by id.
- Every count reads the live revision. A draft shows only as a "Draft open" mark and in the
  Open drafts tile.
- A flag's State reads Off, "N% rollout", "N rollouts", "N rules" or "Default value". The
  canvas's "On for everyone" becomes "Default value".
- Elsewhere compares the switch and the rollout, not the rules. "Only flags that differ" is
  `?differs=1`, filtered on the server.
- Stage 1 shows Last publish and Readers where E draws Payload requests and Streams open.
- Only admins get the Webhooks card, and the handler leaves webhooks out of other roles' props.
- Stage 2 counts payload and evaluation requests per reader by hour, in memory, flushed every
  10 seconds, and keeps 30 days. It counts open streams per process and connection.
- The chart draws one blue line in plain SVG, with no chart package.

## Acceptance criteria

- [ ] `/dashboard` opens the first protected environment, and each card opens its own
- [ ] The flags table shows each flag's State, its Elsewhere and Draft open, 50 a page
- [ ] "Only flags that differ" keeps the right flags across pages
- [ ] Open drafts and Last publish count only what reaches the environment
- [ ] Who reads it lists the environment's connections and keys
- [ ] Admins see each webhook's status, and viewers and editors get no webhooks in the props
- [ ] Payload requests, 304s and evaluations count against their reader by hour, with no
      database query added to a request
- [ ] Open streams add up across processes, and a dead process's rows stop counting
- [ ] The chart, the health chip and each reader's last request show as on board E
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark, as a viewer, an
      editor and an admin
- [ ] All seven gates pass
- [ ] The specs are updated to as-built

## Out of scope

- N2 evaluation counts, N3 flag lifecycle and N4 publish receipts, which the canvas proposes
  for boards D, A and G.
- A project filter on the dashboard.
- The Linear milestone and tickets. The user creates them when the phase starts, and this
  folder takes the first ticket's name then.
