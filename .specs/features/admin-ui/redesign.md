# Admin UI redesign

**Planned**, 2026-12-16. Nothing here is built yet.

The design is the [Feature flags redesign](https://claude.ai/artifact/HYtN72hrc6KBjAqiaWQtp2)
canvas, read at version `1797456138-347d`, which includes the changes made to the flag
list on 2026-12-16. It takes its layout from GrowthBook and keeps the app's zinc colors.
No feature is added or removed.

## Scope

Nine tickets in Linear's Redesign milestone, stacked, the first against `main`. After each
one the app works and every page is reachable, so the stack can stop at any ticket.

| Ticket  | Step                                             | Needs   | Size   | Backend |
|---------|--------------------------------------------------|---------|--------|---------|
| CQR-263 | Group the sidebar and add a top bar              |         | medium | none |
| CQR-264 | Put every list in a card                         | CQR-263 | small  | none |
| CQR-265 | Search flags and list the ones with drafts       | CQR-263 | medium | `flags::index` |
| CQR-266 | Give the flag page four tabs                     | CQR-263 | large  | two GET routes, shared header data |
| CQR-267 | Show environments and rules as cards             | CQR-266 | large  | none |
| CQR-268 | Change the default value from the flag page      | CQR-267 | small  | one PUT route |
| CQR-269 | Add and edit rules in a dialog                   | CQR-267 | medium | two GET routes removed |
| CQR-270 | Review a draft in two columns                    | CQR-266 | medium | group names and publisher in the props |
| CQR-271 | Lay out Test and History                         | CQR-266 | small  | none |

CQR-266 carries the most risk. It moves sections between pages and changes three redirects.
CQR-267 to CQR-271 then change one tab each.

## Decisions

### Where things live

| Page                 | Today                                     | After                                             |
|----------------------|-------------------------------------------|---------------------------------------------------|
| Overview             | `/flags/{flag}`                           | the same                                          |
| Review and publish   | `/flags/{flag}/revisions/{draft number}`  | `/flags/{flag}/draft`                             |
| Test                 | a section of the flag page                | `/flags/{flag}/evaluations/create`                |
| History              | `/flags/{flag}/revisions`                 | the same, with Recent changes moved here          |
| A past revision      | `/flags/{flag}/revisions/{number}`        | the same, under the History tab                   |
| Add or edit a rule   | two pages under `.../rules/`              | a dialog on Overview, the pages and routes removed |
| Default value        | a field of `/flags/{flag}/edit`           | a control on Overview                             |

- **Each tab is a URL, not client state.** A tab can be linked, Back works, and each
  handler loads only what its tab shows. The canvas switches tabs in place because it's
  one component.
- **Review gets a URL without a number.** The tab needs somewhere to go when no draft is
  open. `/flags/{flag}/draft` shows the review, or "Nothing to review". The open draft's
  old URL redirects to it.
- **The revision shown is in the URL too.** `?view=live` on Overview and Test shows the
  live revision while a draft is open. Without it, they show the draft. From Review and
  History, the picker opens Overview.

### The flag list

- **"Active rules" counts the live revision's rules in the environments where the flag is
  on.** Rules in an environment that's off serve nobody, so they don't count. The canvas
  shows the number without defining it. This is the reading that matches its samples.
- **The list no longer says where a flag is on, or which flags have a draft.** The canvas
  dropped both columns. The Drafts tab finds the drafts, and the flag page shows the
  switches.
- **A JSON flag's Default cell is empty**, as on the canvas.
- **Pages stay at 50 flags.** The canvas's 10 is there to show the paging.

### What the canvas doesn't draw

- **Roles keep today's rules.** Viewers get states instead of switches, with no Add, Edit,
  Save or Discard. An editor whose draft reaches a protected environment sees why Publish
  is disabled.
- **The schema warning stays.** A rule on an attribute outside the schema keeps its amber
  line, now inside the rule card.
- **Values that aren't booleans.** Strings and numbers show as code. JSON shows as a code
  block. The default value's control is a select for booleans, and for the other types the
  value with an Edit button that opens a small dialog.
- **Create and edit forms keep their layout.** They change only their back link, for
  breadcrumbs. The dashboard's content doesn't change, and neither do the sign-in,
  accept-invitation and error pages.
- **Badges stay the kit's.** The canvas uses paler green and amber label backgrounds in
  light mode. Matching them would mean changing a kit file.

### One change to the canvas

The review cuts long value lists to four values and "and N more". If the fifth value is the
one that changed, the review would hide the change. The review lists added and removed
values first, and cuts only the unchanged ones.

## Tickets

Every ticket also has to meet these, so they aren't repeated below:

- Checked in the built-in browser at 375 px and 1280 px, light and dark, as a viewer, an
  editor and an admin.
- All seven gates pass.
- The specs are updated to as-built.

### CQR-263. Group the sidebar and add a top bar

**Goal.** Every page sits in the new frame.

- The sidebar groups its links: Dashboard alone, then Features (Flags, Projects, Saved
  groups, Attributes), Delivery (Environments, SDK connections, API keys, Webhooks) and
  Admin (Users, Audit log). The ability checks stay, and a group with no links left isn't
  shown.
- A top bar holds breadcrumbs on the left and the account menu on the right, at every
  width. The sidebar's footer goes.
- Each page names its crumbs in its layout function, such as
  `Edit.layout = ({ project }) => [AppLayout, { crumbs: [...] }]`. They render on the
  server too. `BackLink` is deleted, with its 23 uses.
- `components/card.tsx` is the one card: white with a zinc ring in light mode, white at
  2.5% over the panel in dark. The dark fill is a new shade for the app.
- `sidebar-layout.tsx` is a kit file and has no slot for a top bar. The new frame is the
  app's own component, so the kit file stays as shipped.

**Files.** `layouts/app-layout.tsx`, `components/card.tsx`, `components/breadcrumbs.tsx`,
and the 23 pages with a back link.

**Accept when**

- [x] Every signed-in page shows its crumbs, and each crumb but the last is a link
- [x] Viewers and editors don't see Webhooks or Users, and Admin still shows Audit log
- [x] On a phone the menu button opens the same groups
- [x] No page has a back link

**As-built, 2026-12-16.** The first crumb comes from the sidebar item the URL is under, so a
page names only what follows. On a phone the trail is the page and its parent.
`components/card.tsx` moved to CQR-264, its first use.

### CQR-264. Put every list in a card

**Goal.** The other list pages match the canvas's Saved groups page.

- `components/page-header.tsx` takes a title, one line on what the page is for, and the
  action. Projects, Saved groups, Attributes, Environments, SDK connections, API keys,
  Webhooks, Users and Audit log use it.
- Each table sits in a `Card`. Columns, empty states, filters and notices don't change.

**Files.** The nine `Index.tsx` pages and `components/page-header.tsx`.

**Accept when**

- [x] All nine lists share the header and the card
- [x] A wide table scrolls inside its card, and the page doesn't scroll sideways

**As-built, 2026-12-16.** `components/card.tsx` comes with this ticket, with a `TableCard`
beside `Card`. The audit log is a list, so it sits in a plain `Card`. The create buttons
have the canvas's plus icon.

### CQR-265. Search flags and list the ones with drafts

**Goal.** The flag list matches the canvas.

- `FlagFilter` gains `search`, which matches any part of the key, and `status=draft`,
  which keeps flags with an open draft. Both combine with `project`, and paging keeps all
  three.
- The props gain the two tabs' counts. Both counts respect the search and the project.
- The columns are Key, Project, Active rules, Type, Default and Last updated. The count
  comes from `with_count` on each live environment row, so no rules are loaded.
  `activeRules(flag)` replaces `enabledEnvironmentIds`, which has no other use.
- Typing searches after a short pause and replaces the history entry.
- "No flags match" offers "Show all flags". The existing empty states for no flags and
  empty projects stay.

**Files.** `src/http/handlers/flags.rs`, `pages/Flags/Index.tsx`,
`lib/flag-environments.ts` and its test, `types/index.ts`, `tests/flags.rs`.

**Accept when**

- [x] `/flags?search=checkout&status=draft&project=none` applies all three, and page 2
      keeps them
- [x] Rules in an environment where the flag is off don't count
- [x] A draft's unpublished rules don't count
- [x] A published or discarded draft leaves the Drafts tab

**As-built, 2026-12-16.** The shared paginator linked to a bare `?page=N` and dropped every
filter, on this list and the audit log, so this ticket fixes it. An empty Drafts tab says
"No open drafts". The tabs are `components/link-tabs.tsx`, which CQR-266 reuses.

### CQR-266. Give the flag page four tabs

**Goal.** Overview, Review and publish, Test and History share one header. Their contents
move with little restyling.

- `layouts/flag-layout.tsx` sits inside `AppLayout` and holds the key, type,
  description, project and dates, the revision picker, the actions menu (Edit details,
  Delete flag), the tabs and the draft bar. The Review tab shows the number of changes,
  and hides the draft bar.
- `flags::header(&flag)` gives every tab the live revision's number and the draft's number
  and change count.
- New routes: `GET /flags/{flag}/draft` (`flags::draft::show`) and
  `GET /flags/{flag}/evaluations/create` (`flags::evaluations::create`).
- Redirects: evaluating returns to Test, restoring opens `/draft`, and
  `/revisions/{number}` redirects there for the open draft. Publishing and discarding
  still return to Overview.
- `recent_events` moves from the flag page's props to History's.

**Files.** `src/http/handlers/flags.rs`, `flags/draft.rs`, `flags/evaluations.rs`,
`flags/revisions.rs`, `flags/revisions/restorations.rs`, `routes/web.rs`,
`layouts/flag-layout.tsx`, `pages/Flags/{Show,Draft}.tsx`,
`pages/Flags/Evaluations/Create.tsx`, `pages/Flags/Revisions/*.tsx`, `tests/flags.rs`,
`tests/flag_revisions.rs`, `tests/evaluations.rs`.

**Accept when**

- [x] Each tab opens from its URL, with the same header
- [x] With no draft, Review says there's nothing to review and links to Overview
- [x] `?view=live` is read-only while a draft is open, and Test evaluates the revision shown
- [x] The open draft's old URL redirects to `/draft`, and a past revision's still opens
- [x] Publish, discard, restore and delete work from their new places

**As-built, 2026-12-16.** `flags::header` also takes the loaded revisions, so Overview and
Test don't load them twice, and the project is in it. The change list moved to
`components/revision-changes.tsx`, shared by the review and past revisions. The default
value moved under the environments, as in the canvas. Evaluating the live revision while a
draft is open returns to `?view=live`.

### CQR-267. Show environments and rules as cards

**Goal.** The Overview matches the canvas.

- The Environments card has a row per environment with its description, its Protected
  badge and its switch.
- The Rules card has a tab per environment with its rule count. It opens on the first
  protected environment, or the first one when none is protected. Changing a rule keeps
  the open tab.
- A rule card shows its number, its description as the title, If and And lines, Serve and
  To, with the rollout as a bar and an inline percentage. Save to draft appears once the
  percentage changes.
- Lists longer than four values show four and "and N more".
- With a draft open, a rule that isn't in the live revision is marked New, and one that
  differs is marked Edited. Rules match by `origin_id`. A rule that only moved isn't
  marked.
- "Everyone else gets the default value" closes the list.

**Files.** `pages/Flags/Show.tsx`, `components/{environments-card,rules-card,rule-card}.tsx`,
`components/rule-sentence.tsx`, `lib/targeting-rules.ts`, `lib/rule-marks.ts` and their
tests.

**Accept when**

- [x] Switches, order and percentages still save to the draft
- [x] New and Edited match what the review lists
- [x] A list of 204 IDs takes one line on a desktop
- [x] With no environments, the page still links to create one

**As-built, 2026-12-16.** A condition takes at most 100 values, so the longest list ends in
"and 96 more". The Default value section went, since the last row has the value. The add and
edit pages still return to the first tab, until CQR-269 makes them a dialog. The tab rows
scroll to the current tab on a phone, the flag's own four included.

### CQR-268. Change the default value from the flag page

**Goal.** The default value is edited where it's read.

- `PUT /flags/{flag}/default-value` (`flags::default_value::update`) checks the value
  against the flag's type and writes it to the draft. An unchanged value opens no draft.
- `EditFlag` and `/flags/{flag}/edit` keep the description and the project, which save at
  once. The default value leaves both, so it has one way in.

**Files.** `src/http/handlers/flags.rs`, `flags/default_value.rs`, `routes/web.rs`,
`pages/Flags/{Show,Edit}.tsx`, `components/default-value-input.tsx`, `tests/flags.rs`.

**Accept when**

- [x] Each of the four types can be changed, and a value of the wrong type shows an error
- [x] Viewers get a 403 and see only the value
- [x] Editing the details never opens a draft

**As-built, 2026-12-16.** The control is `components/default-value-control.tsx`. The select
saves on change, as the role select on Users does. `DefaultValueInput` needed no change.

### CQR-269. Add and edit rules in a dialog

**Goal.** Rules change without leaving the flag page.

- `TargetingRuleForm` moves into a dialog, in the canvas's order: Description, Conditions,
  Serve, Rollout. The rollout has a slider and a number that stay in step.
- The dialog says where the change goes: draft revision 7, or a new draft if none is open.
- A validation error keeps the dialog open with what was typed. Saving closes it.
- Delete rule is in the dialog's footer with no second question. It only changes the
  draft, and discarding the draft brings the rule back.
- The flag page gets every saved group, as the rule pages do today, for the group select.
- `Flags/Rules/Create`, `Flags/Rules/Edit` and their two GET routes are deleted. Saved
  links to them will return a 404.

**Files.** `components/{rule-dialog,targeting-rule-form,percentage-input}.tsx`,
`pages/Flags/Show.tsx`, `src/http/handlers/flags.rs`, `flags/environments/rules.rs`,
`routes/web.rs`, `tests/targeting_rules.rs`.

**Accept when**

- [x] Adding, editing and deleting a rule works with and without a draft open
- [x] A server error shows beside its field, with nothing typed lost
- [x] Every operator and attribute type from CQR-257 still works
- [x] Escape and Cancel close the dialog, and focus returns to the button that opened it

**As-built, 2026-12-16.** As planned, with two things to note. A refused save also moves the
focus to the first field with an error. The old add link is a 405, not a 404, because
`/rules/{rule}` still takes PUT and DELETE. The edit link is a 404.

### CQR-270. Review a draft in two columns

**Goal.** The review shows what changes on the left and publishes on the right.

- Changes are grouped by environment, with the default value under "Every environment".
  Unchanged environments share one line.
- Switches, default values and rollouts read as before and after. An edited rule shows Was
  and Now, with the parts that differ in color.
- A rollout shows both percentages on one bar. "Everyone already in the rollout stays in
  it" shows only when the percentage grows and the attribute is the same, because another
  attribute puts users in other buckets.
- Rules name their saved groups, as the flag page does. Today the review shows keys.
- Activity says who opened the draft and who published the live revision. Both come from
  the revisions, so there's no new query on the audit log.
- The Publish panel says which environments the draft reaches. It has the comment, Publish
  and Discard, or the reason Publish is disabled.

**Files.** `src/http/handlers/flags/draft.rs`, `flags/revisions.rs`,
`pages/Flags/Draft.tsx`, `pages/Flags/Revisions/Show.tsx`, `lib/revision-changes.ts` and
its test, `tests/flag_revisions.rs`.

**Accept when**

- [x] All seven kinds of change read correctly
- [x] A changed value in a long list is always visible
- [x] An editor sees why they can't publish to production
- [x] On a phone, the Publish panel comes after the changes

**As-built, 2026-12-16.** As planned. An edited description is a before and after of its own,
because a rule's sentence doesn't include it. An added or removed rule shows every value of a
long list, since all of them are new or gone. A past revision's page uses the same card. A
draft with only a new default value, on a flag that's off everywhere, says that publishing
reaches no environment yet.

### CQR-271. Lay out Test and History

**Goal.** The last two tabs match the canvas.

- Test has the attributes on the left and each environment's value and reason on the
  right. Evaluating keeps what was typed.
- History lists each revision with its status, comment, changes and people. The draft has
  Review. Past published revisions have Restore, disabled while a draft is open.
- Each revision's number still opens its own page. The canvas doesn't link it, and the
  comparison would have no other way in.
- Recent changes sits beside the list and links to the audit log.

**Files.** `pages/Flags/Evaluations/Create.tsx`, `pages/Flags/Revisions/Index.tsx`,
`components/test-attributes-input.tsx`.

**Accept when**

- [x] Fields and JSON both work, with and without a schema
- [x] Restore opens the new draft's review
- [x] Discarded revisions can be opened but not restored

**As-built, 2026-12-17.** As planned, with no backend change. A result names the rule's
description beside its number when it has one. Beside the results, the fields take one column
from `xl` up, and two again from `2xl`. The Restore request moved into
`components/restore-button.tsx`, which a revision's own page uses too.

## Risks

- **Moved pages break existing tests.** Ten test assertions name the flag, revision or rule
  pages. CQR-266 and CQR-269 change those tests first.
- **Long rule forms in a dialog.** Twenty conditions scroll. CQR-269 checks the kit's selects
  and comboboxes inside the dialog on a phone before the old pages go.
- **Every saved group loads with the flag page.** The rule form already does this. If
  groups grow large, the prop can load when the dialog opens.
- **The dev server can miss Tailwind classes in new files**, as CQR-246 found. Touching
  the file fixes it. Production builds aren't affected.

## Workflow

- Branch CQR-263 from `origin/main`. The current checkout, `feat/deliver-webhooks`, has the
  same files but isn't `main`.
- One cycle folder, branch and PR per ticket, and one commit per task, as before.
- CQR-263's as-built also records feature 11 as merged in PRs #58 to #61, which the specs still
  call in review.
