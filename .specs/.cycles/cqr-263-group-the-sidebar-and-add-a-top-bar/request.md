# Request: Group the sidebar and add a top bar

|                  |                                                                                          |
|------------------|------------------------------------------------------------------------------------------|
| **Source**       | Linear [CQR-263](https://linear.app/cqr/issue/CQR-263/group-the-sidebar-and-add-a-top-bar), team `CQR`, project "rs-feature-flags", milestone "Redesign". Step 1 of 9. Created 2026-12-16. |
| **Branch**       | `feat/group-sidebar-and-top-bar`, cut from `main` at `7a92ded`. The PR targets `main`.    |
| **User framing** | "I want you to start implementing each one of issues for this item. For each of them: start by creating a cycle with plan.md and tasks.md and commit them, start implementing each task inside the cycle, commit after finishing each of them." |
| **Type**         | Design. One layout, one component and the pages with a back link. No backend change.      |
| **Size**         | Medium.                                                                                  |
| **Blocked by**   | Nothing.                                                                                 |
| **Blocks**       | [CQR-264](https://linear.app/cqr/issue/CQR-264), which puts the lists in cards.           |
| **Refined**      | No question round. The decisions are in [the redesign plan](../../features/admin-ui/redesign.md), which the user approved with the tickets. |

> This file records the brief **as received**.

## Goal

Every page sits in the new frame: a grouped sidebar, and a top bar with breadcrumbs.

## Decisions

- The sidebar groups its links: Dashboard alone, then Features (Flags, Projects, Saved
  groups, Attributes), Delivery (Environments, SDK connections, API keys, Webhooks) and
  Admin (Users, Audit log). The ability checks stay, and a group with no links left isn't
  shown.
- A top bar holds breadcrumbs on the left and the account menu on the right, at every
  width. The sidebar's footer goes.
- Each page names its crumbs in its layout function, so they render on the server too.
  `BackLink` is deleted, with its 23 uses.
- `components/card.tsx` is the one card: white with a zinc ring in light mode, white at
  2.5% over the panel in dark.
- `sidebar-layout.tsx` is a kit file and has no slot for a top bar. The new frame is the
  app's own component, so the kit file stays as shipped.
- Create and edit forms keep their layout and change only their back link. The dashboard's
  content doesn't change, and neither do the sign-in, accept-invitation and error pages.

## Acceptance criteria

- [ ] Every signed-in page shows its crumbs, and each crumb but the last is a link
- [ ] Viewers and editors don't see Webhooks or Users, and Admin still shows Audit log
- [ ] On a phone the menu button opens the same groups
- [ ] No page has a back link
- [ ] Checked in the built-in browser at 375 px and 1280 px, light and dark, as a viewer, an
      editor and an admin
- [ ] All seven gates pass
- [ ] The specs are updated to as-built
