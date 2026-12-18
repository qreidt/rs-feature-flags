# Admin UI feature

## Status

**Partly implemented.** Specified in the Catalyst integration plan and tracked as
CQR-196 to CQR-202.

- **Implemented, CQR-196 and CQR-197:** the kit's dependencies and its 27 components in
  `resources/js/components/catalyst/`, built in the cycle
  [`cqr-196-catalyst-ui-kit-dependencies`](../../.cycles/cqr-196-catalyst-ui-kit-dependencies/).
  On `main` since 2026-12-04. The sign-in page from CQR-201 is the first to render them.
- **Implemented, CQR-198 and CQR-199:** Inertia links with a development warning for
  non-app URLs, and the Inter font. Built 2026-12-04 in the cycle
  [`cqr-198-route-catalyst-links-through-inertia`](../../.cycles/cqr-198-route-catalyst-links-through-inertia/),
  on `main` since 2026-12-04. The sidebar shell is the first page that renders Catalyst
  links (CQR-200). The production build has no development link warning.
- **Implemented, CQR-201:** sign in and out, and the signed-in user on every page. Built
  2026-12-04 in the cycle
  [`cqr-201-add-sign-in-and-sign-out`](../../.cycles/cqr-201-add-sign-in-and-sign-out/),
  on `main` since 2026-12-04. The sign-in page is the first page that renders kit
  components. `app.html` carries the kit demo's page colors on `<html>`, so it reads in
  dark mode at every width.
- **Implemented, CQR-200 with CQR-202 folded in:** the sidebar shell, the dashboard
  behind auth, the Welcome page removed, and Inertia history encryption. Built
  2026-12-05 in the cycle
  [`cqr-200-build-the-app-shell-layout`](../../.cycles/cqr-200-build-the-app-shell-layout/),
  on `main` since 2026-12-05.
- **Implemented, the dashboard cycle:** board E of the [dashboard plan](./dashboard.md) at
  `/dashboard`, in place of the CQR-202 placeholder. Built 2026-12-17 in the cycle
  [`dashboard`](../../.cycles/dashboard/) on `feat/dashboard`, in review as PR #71, with no
  ticket yet.

## Goal

The web admin where people sign in and manage flags, environments, keys and rules. It is
built from Catalyst, the Tailwind Plus application UI kit, rendered as Inertia pages.

## Design decisions

- **The kit is copied, not installed.** Catalyst ships as `.tsx` files. They live in
  `resources/js/components/catalyst/`, apart from the app's own components.
- **The kit stays close to how it ships.** Formatting to the repo's style is allowed.
  Every other change to a kit file is recorded as an as-built delta in the cycle that made
  it. `link.tsx` was the one planned change, made in CQR-198: it renders Inertia's `Link`,
  its TODO comment is gone, and it calls the development warning hook. Details are in
  that cycle's
  [as-built notes](../../.cycles/cqr-198-route-catalyst-links-through-inertia/plan.md#as-built-notes).
- **Kit files pass the repo's lint, no ignores.** `vp check` lints with `denyWarnings`.
  The kit tripped it twice, and both fixes are type-only:
  - `input.tsx`: `DateType` is a literal union. In the kit it collapsed to `string`, so
    the `type` prop accepted any string.
  - `pagination.tsx`: `PaginationPage` children are `string | number`, since they are
    interpolated into the aria-label.

  Details are in the cycle's
  [as-built notes](../../.cycles/cqr-196-catalyst-ui-kit-dependencies/plan.md#as-built-notes).
- **Links go through Inertia** (CQR-198). `link.tsx` wraps Inertia's `Link` inside
  Headless UI's `DataInteractive`, with props typed `InertiaLinkProps`, as in Catalyst's
  docs. Every Catalyst link accepts Inertia's visit options, such as `method`,
  `preserveScroll` and `prefetch`. A link with a non-GET `method` renders as a `<button>`.
- **Catalyst links are for app URLs only** (CQR-198). External URLs, `mailto:` and `tel:`
  links and download links are plain `<a>` tags. An app URL is a path, a query such as
  `?page=2`, or an absolute URL on the app's origin. In development, `link.tsx` logs a
  console warning for any other `href`, and for a link with `download`. The check is
  `isAppHref` in `resources/js/lib/app-href.ts`, covered by `npm test`. Production
  builds carry neither the warning hook nor the check.
- **Inter is the font** (CQR-199): `InterVariable` from `https://rsms.me/inter/inter.css`,
  with the `cv11` feature for the single-storey `a`, as in the kit's demo. fonts.bunny.net
  was the first choice, but its build of Inter ignores `cv11`. The Inertia progress bar
  is zinc 500, `#71717a`.
- **A sidebar and a top bar are the shell** (CQR-200, rebuilt in CQR-263).
  `layouts/app-layout.tsx` in the frame of `layouts/app-frame.tsx`. The header is the
  app's name from `APP_NAME`, with a flag icon, linking to the dashboard. The sidebar
  groups its links: Dashboard alone, then Features (Flags, Projects, Saved groups,
  Attributes), Delivery (Environments, SDK connections, API keys, Webhooks) and Admin
  (Users, Audit log). An item is current when the path is its URL or sits under it. A
  group with no item the user can see isn't shown. On a phone the same groups open from
  the menu button.
- **Breadcrumbs lead back** (CQR-263). They sit in the top bar, from the sidebar item to
  the page, and replace the back link above 23 headings. Each crumb but the last is a
  link, keys are in mono, and a phone shows the page and its parent only. A thing whose
  only page is its edit form, such as an environment, goes by its name or key there.
- **Nav items lead somewhere only once their feature ships** (CQR-200, decision 2).
  Until then, an item was a link that 404'd and showed the starter's `Error` page,
  outside the shell. That page is light only. Every item works now: Flags since
  CQR-204, Environments since CQR-209, SDK connections since CQR-225 and API keys
  since CQR-228.
- **Lists sit in cards** (CQR-264). Each list page opens with `PageHeader`: the title, one
  line on what the page is for, and the create button with a plus icon for those who can
  use it. The table fills a `TableCard`, white with a zinc ring in light mode and white at
  2.5% in dark, and scrolls sideways inside it on a phone.
- **The user menu holds Sign out only** (CQR-200). It shows the user's initials, name
  and email, since users have no picture. Since CQR-263 it sits at the right of the top
  bar at every width, under the initials and, from `sm` up, the name.
- **The dashboard is the home page** (CQR-202, folded into CQR-200). Since the dashboard
  cycle it shows one environment at a time, as the [dashboard plan](./dashboard.md) says.
  Cards pick it, four tiles count its flags on, requests, open streams and open drafts, and
  its flags show how each differs elsewhere. A chart draws its requests per hour, Who reads
  it lists its readers with their traffic, and admins see its webhooks. The CQR-202
  placeholder said "No flags yet" even when flags existed. It is gone.
- **Flags are listed at `/flags`** (CQR-204, laid out again in CQR-265). A table, newest
  update first, 50 per page, with Key, Project, Active rules, a colored Type badge,
  Default as JSON and Last updated. Active rules counts the published rules in the
  environments where the flag is on. A JSON flag's Default is blank, since its value is
  too long to read there. Two tabs, "All flags" and "Drafts", carry their counts under the
  current search and project. The list doesn't show where a flag is on, so the
  Environments column of CQR-212 is gone; the flag page has the switches.
- **The flags list searches by key** (CQR-265). "Search by key" matches any part of the
  key and runs once typing pauses. The search, the project and the tab combine in the
  URL, and paging keeps them. With nothing to list: "No flags match" for a search, "No
  open drafts" for an empty Drafts tab, each with "Show all flags".
  With no flags, the same empty state as the dashboard. Its "Create flag" button opens
  the form.
- **Each flag has a page at `/flags/{key}`** (CQR-205). The list rows link to it. It
  shows the key with its type badge, then the description, type, default value and
  dates, with a back link to the list. Rules will join it with feature 3.
- **Flags are created at `/flags/create`** (CQR-206). Key, type, an optional
  description and a default value whose input follows the type. Key and type can't
  change later, and the form says so. Errors show under each field, all at once.
  Saving opens the new flag's page.
- **Flags are edited at `/flags/{key}/edit` and deleted from their page** (CQR-207).
  The form changes the description and the project, and shows key and type as
  disabled fields. Both save at once, without a draft. Delete asks in a dialog that names the key, and can't be undone.
- **Environments are listed at `/environments` and created at `/environments/create`**
  (CQR-209). A table with the key in monospace, the description (a dash when empty)
  and the created date, oldest first, not paginated. With none, an empty state with
  the sidebar's stack icon. The form has key and description, says the key can't
  change later, and returns to the list.
- **Environments are edited at `/environments/{key}/edit`, and deleted from there**
  (CQR-210). List rows link to the form. It changes the description only and shows
  the key as a disabled field. Delete asks in a dialog that names the key and warns
  that every flag's state in the environment goes with it. It can't be undone and
  returns to the list.
- **A flag's page has a switch per environment** (CQR-211). In the Environments card since
  CQR-267, which explains that off means apps get no value: a tile per environment, oldest
  first, side by side when there's room, with its key, its description, a Protected badge
  when it has one, and a green `Switch`. Flipping one saves at once and keeps the scroll
  position. With no environments, a line links to `/environments`.
- **The Rules card has a tab per environment** (CQR-215, CQR-267). Each tab counts its
  rules. The card opens on the first protected environment, or the first one, and stays on
  the open tab while the page's controls change things. Each rule is a card: its number,
  its description as the title ("Everyone" for a rule with no conditions, else "No
  description"), then "If" and "And" lines such as "`country` is one of `BR`, `PT`",
  "Serve" with the value, and "To" for a rollout. A list longer than four values ends with
  "and 96 more". The last row, "Everyone else gets the default value", has the value. An
  off environment says apps get no value there. One with no rules says "No rules. Everyone
  gets the default value".
- **The default value changes where it's read** (CQR-268). In the last row of the Rules
  card, a boolean has a select that saves on change. The other types show the value with an
  Edit button, which opens a dialog, "Edit default value", with "Save to draft". A value of
  the wrong type is an error in the dialog. Viewers and the live view show the value alone.
- **A draft marks what it adds and edits** (CQR-267). Beside the title, an amber New for a
  rule the live revision lacks, or Edited for one whose description, conditions, value or
  rollout differs. A rule that only moved has no mark.
- **Rules are added in a dialog** (CQR-216, CQR-269). The Rules card's "Add rule" button
  adds to the open tab's environment, and the dialog's title names it: "Add rule in
  `production`". Below, it says "Changes go to draft revision 7." or "Saving opens a new
  draft.". The form has an
  optional description, then condition rows reading "If" and "And": attribute,
  operator in words, and a value, or a textarea of one value per line for "is one of"
  and "is none of". Rows add up to 20 and each has a remove button. With none, the
  form says the rule matches everyone. The serve input is the flag's default value
  input for its type, labeled "Serve". A bad submit shows every error at once, under
  its row, keeps what was typed and moves the focus to the first one. A new rule goes last,
  and adding one never turns the flag on. Escape, Cancel and a save close the dialog, the
  focus goes back to the button that opened it, and the tab stays.
- **A rule is edited and deleted in the same dialog** (CQR-217, CQR-269). Each rule's card
  has a plain "Edit". The form is the add form, filled in, and saving keeps the rule's
  place. "Delete rule", in the footer, asks nothing: it only changes the draft, and
  discarding the draft brings the rule back. The other rules keep their order.
- **Rules move one step at a time** (CQR-218). Each rule's card has up and down arrows
  before "Edit". The first rule's up arrow and the last one's down arrow are disabled. A
  move saves at once and keeps the scroll position. No drag and drop in v1.
- **The flag page tests a user's attributes** (CQR-219). "Test attributes", on the Test
  tab since CQR-266: a monospace textarea for a JSON object, with `{"country": "BR",
  "plan": "pro"}` as its placeholder, and an "Evaluate" button. Results show beside it
  since CQR-271, under "What this user gets" and the revision it ran on: each
  environment, what it serves, or "No value" when off, and why: "Off", "Rule N" as the
  list above numbers it with its description, or "Default value". Before a run the card
  says to choose Evaluate. On a phone the results come after the form. The textarea
  keeps its text, and anything that isn't a JSON object is an error under it. Nothing is
  saved, and leaving the page or changing the revision clears the results.
- **A rule can roll out to a share of the users it matches** (CQR-222). Last in the form, a
  "Roll out to a percentage of users" switch shows two fields: a Percentage, a slider and a
  number with a `%` suffix that stay in step (CQR-269), starting at 10%, and "Bucket users
  by", a monospace attribute starting at `id`, described with `account_id` keeping accounts
  together. Turning the switch off and saving removes the rollout. On the flag page the
  rule's "To" line has a bar and "25% of users by `id`".
- **A rollout widens from the flag page** (CQR-223). The percentage on a rule's "To" line is
  a field for those who change flags. The bar follows what's typed, and "Save to draft"
  shows once it differs from what's saved (CQR-267). Saving keeps the scroll position; an
  error shows under that rule only, with the typed text. Rules without a rollout show no
  field: turning one on or off stays in the rule form.
- **SDK connections are listed at `/sdk-connections` and created at
  `/sdk-connections/create`** (CQR-225). A table with the name, the environment's key
  as a zinc monospace badge, the client key in monospace with a Copy button, and the
  created date, oldest first, not paginated. With none, an empty state with the
  sidebar's code bracket icon. The form has a name, described as what reads the flags,
  and an environment select starting on "Choose an environment", described as fixed
  once created. Saving opens the new connection's page (CQR-226).
- **Each SDK connection has a page at `/sdk-connections/{id}`, edited and deleted at
  `/sdk-connections/{id}/edit`** (CQR-226). List rows link to the page. A description
  list shows the name, the environment as a badge, the key with Copy and a note that
  the key is public and goes into app code, the endpoint URL with Copy (CQR-229), and
  the created time. Since CQR-259 the endpoint row reads "Payload URL", and a "Stream
  URL" row follows it with Copy and the line "Sends the payload's ETag on connect, and
  a new one each time it changes." The endpoint is absolute, from the page's own host, and wraps
  anywhere on narrow screens. Below it, "Use it in your app" (CQR-233) says to install
  the SDK from the repository's `sdk/` folder and shows a snippet with the app's
  `APP_URL` and this key, with Copy beside the heading. Since CQR-260 the snippet turns
  on `streaming` and ends with a `subscribe` call, and the paragraph adds that
  published changes arrive on their own and that Node passes `EventSource` from a
  package such as `eventsource`. The edit form
  changes the name only, with the environment and key as disabled fields, and saving
  returns to the page. Delete asks in a dialog that says apps using the key stop
  getting flags. It can't be undone and returns to the list.
- **Copy buttons say what happened** (CQR-225). `CopyButton` writes its text to the
  clipboard and reads "Copied" with a check, or "Couldn't copy" with a cross, for two
  seconds. The connection page reuses it for the key (CQR-226), the endpoint
  (CQR-229) and the stream URL (CQR-259), and for the SDK snippet
  (CQR-233), and the new-key callout for the secret (CQR-228) and its `curl` call
  (CQR-232). In a linked table row it needs `relative` to sit above the row's link.
- **API keys are listed at `/api-keys` and created at `/api-keys/create`** (CQR-228).
  A table with the name, the environment's key as a zinc monospace badge, the prefix
  in monospace as `sk_Ab3dE…`, the created date and a Delete button, newest first, not
  paginated. Rows aren't links: a key has no page and no edit form. With none, an
  empty state with the sidebar's key icon. The form has a line under the heading
  saying what a key is for, a name described as what uses the key, and an environment
  select described as fixed once created. Saving returns to the list with a green
  callout above the table: the key's name, "Copy this key now. You won't see it
  again." and the full secret with Copy. Under it, "Try it:" with its own Copy and a
  `curl` call to `POST /api/evaluations` with the app's URL and the secret, in a
  monospace block that scrolls sideways like the connection page's snippet (CQR-232).
  The callout is flash data, so it's gone on the
  next visit or a reload. Delete asks in a dialog that names the key and says backends
  using it in its environment get a 401 from their next request. It can't be undone.
- **No public sign-up.** The first admin comes from the `database` seeder,
  `test@example.com`, for local development only. There is no console command, so there
  is no way to create a user in production yet (CQR-201, decision 1).
- **The sign-in page is the kit demo's, trimmed** (CQR-201). `pages/Auth/Login.tsx` in
  `layouts/auth-layout.tsx`, around the kit's `AuthLayout`: email, password, "Remember
  me" and a Sign in button. No logo, no forgot-password link and no sign-up line. Wrong
  credentials and the lockout after 5 failed attempts in a minute show as errors under
  the email field.
- **Every page knows who is signed in** (CQR-201). The shared prop `auth.user` holds the
  `id`, `name` and `email`, or `null`, and `role` since CQR-234. The sidebar's user menu
  reads it (CQR-200).
- **A role sees only what it can use** (CQR-235). The shared prop `auth.can` says which
  resources the user manages. Without it a page drops its Create, Edit and Delete
  buttons, the empty state keeps its text but loses its button, and environment rows
  stop being links. On the flag page each switch becomes a green On or zinc Off badge,
  and Add rule, the move arrows, each rule's Edit and its rollout field go. The server
  refuses the same writes, so hiding is only for clarity.
- **A protected environment says why it's locked** (CQR-236). The environment forms
  have a "Protected" switch, and the list a zinc "Protected" badge with a lock beside
  the key. On the flag page, an editor sees a protected environment's On or Off badge
  and "Only admins can change {environment}." with a lock, where its switch and rule
  controls would be. The page reads `changeable_environments`, which the server fills
  from the policy. Since CQR-245 editors change protected environments in the draft, so
  the lock and the prop are gone; a protected environment carries a zinc "Protected"
  badge on the flag page instead.
- **Changes wait in a draft** (CQR-245). The first change to a switch, rule, order,
  rollout or default value opens the flag's draft. The flag's
  tabs then show an amber bar, "Draft revision 2 · 1 change · not live yet", with a plain
  "Discard draft" behind a dialog ("Discard revision 2?", "Its one change is dropped. Apps
  keep revision 1. The draft stays in the history as Discarded."). Overview and Test show
  the draft. Until CQR-266 a Live tab showed what apps have; the revision picker does now.
  The default value's dialog and the rule dialog say a save changes the draft.
- **A draft is reviewed, then published** (CQR-246, laid out in CQR-270). The "Review and
  publish" tab, at `/flags/{flag}/draft` since CQR-266, has "What changes in revision 3" on
  the left: the change count, the default value under "Every environment", then each
  environment that changes. Environments whose switches and rules stay the same share one
  line. A switch, a default value and a rollout read as before and after, the old one struck
  through in red and the new one bold in green. A rollout also has both percentages on one
  bar, and says whether users stay in it. An edited rule shows Was and Now with only the
  differing parts in color, and a long value list always shows the values that came or went.
  Under that, Activity says who opened the draft and who published the live revision.
- **The Publish panel** (CQR-270) is on the right, and stays in view while the changes
  scroll. On a phone it comes after the changes. It says which environments publishing
  reaches, then has a Comment field, "Publish revision 3" and Discard. An editor who can't
  publish sees "An admin has to publish changes to production." and a disabled button, with no
  comment field. An empty draft says there's nothing to publish and offers Discard. Viewers
  have no panel. After Publish the flag page shows a green "Published revision 3. Apps get it
  on their next request."
- **Every revision stays in the history** (CQR-247, laid out in CQR-271). The History
  tab, at `/flags/{flag}/revisions`, is a card listing each revision, newest first:
  "Revision 3" as a link to its page, the status badge (Live, Draft, Published,
  Discarded), the comment, a one-line summary, and who made and published it with the
  date. The draft has Review. For those who change flags, past published revisions have
  Restore, disabled while a draft is open; a note under the list says what Restore does,
  or names the draft to discard or publish first. Discarded revisions open but have no
  Restore. A past revision's page is read-only, says which revision it's compared with,
  shows its changes as the review does, and offers "Restore this revision" as an outline
  button, or "Discard the open draft first" linking to the draft.
- **The audit log reads as sentences** (CQR-249). Audit log, last in the sidebar for
  every role, opens `/audit-log`: two selects, Everyone or one person and All subjects
  or one kind, then one line per event, "Test User published revision 4 of
  `checkout-redesign`: Widen to 10%" with its time on the right, or under it on a
  narrow screen. A subject that still exists is a link; a deleted one is plain text.
  `?flag={key}` adds "Showing `key` only. Show every flag". 50 a page with the
  shared paginator. A flag's History tab has Recent changes beside the list since CQR-271,
  or under it on a phone: its last five events without the flag's name, each with its time
  under it, and "See all in the audit log".
- **A flag's page has four tabs** (CQR-266): Overview, Review and publish, Test and
  History. Each has its own URL, and they share a header: the key with its type badge, the
  description, the project, and the dates it was created and updated. On the right, a
  picker names the revision shown, "Revision 2" with a Draft or Live badge, and offers the
  other one and "See all revisions". Those who change flags also get a menu with "Edit
  details" and "Delete flag". The Review tab counts the draft's changes in amber, and says
  "Nothing to review" when no draft is open. `?view=live` on Overview and Test shows what
  apps have while a draft is open, with states in place of switches and no other controls.
  On a phone the tabs scroll sideways.
- **Users is admin-only** (CQR-237), and so is Webhooks since CQR-261. The sidebar
  shows Users, after API keys and Webhooks, only when `auth.can.manage_users`. `/users` lists name, email, role and date
  added. Your own row reads "You" with your role as a badge; every other row has a
  native role select that saves on change, its value from the server so a refused
  change snaps back, and Remove behind a dialog: "Remove {name}?", "They lose access on
  their next request. This can't be undone." An error from either shows above the
  table.
- **Webhooks sit after API keys in the sidebar, for admins** (CQR-261), with a bell
  icon, shown when `auth.can.manage_webhooks`; a sidebar item names the ability that
  shows it in `can`. `/webhooks` lists name with an Enabled or Disabled badge, URL,
  environment or "All environments", and events, by name; empty, it explains what a
  webhook does. "Add webhook" opens a form shared with edit: Name, URL with the https
  rule in its hint, an Environment select with "All environments" first, Events as
  checkboxes with a line each, `flags.published` ticked for a new one, and an Enabled
  switch, on for a new one. The webhook's page lists URL, environment, events, the
  signing secret in full with Copy and Rotate, and created. Rotate asks "Rotate the
  secret of {name}?", "The receiver rejects them until it has the new one, so update
  it right away.", and the page then says "Secret rotated. Give the new secret to the
  receiver." Edit has Delete behind "Delete {name}?", "It stops getting deliveries,
  and its secret is gone for good."
- **The webhook's page sends a test and lists deliveries** (CQR-262). Send test sits
  beside Edit in the header and queues a `ping`, even to a disabled webhook; the page
  then says "Test event queued. Its delivery shows under Deliveries once sent." and
  reloads the deliveries every 2 seconds for 10 seconds. Deliveries, below the details,
  says "The last 20 attempts, newest first. A failed one is tried again after 1 minute,
  5 minutes, 30 minutes and 2 hours, then given up." Its table has Event, with the
  event id under it, Attempt, Result, Time in milliseconds and When. Result is a lime
  badge for a 2xx, red for another status, or a red "No response" badge over the error.
  Empty, it says "No deliveries yet. Send test to try this webhook." On a phone the
  table scrolls inside itself.
- **An invitation link shows once, like an API key's secret** (CQR-238). "Invite user"
  in the `/users` header opens `/invitations/create`: email, and a role select with
  Viewer first under the hint "Viewers read. Editors change flags. Admins also run
  environments, keys and users." "Create link" lands back on
  `/users` with a green callout, "Invitation for {email}", "Send this link yourself.
  You won't see it again. It expires on {date}.", the link and Copy. Under the users,
  "Pending invitations" lists email, role, invited by ("Someone removed" when the
  inviter is gone) and expiry, with Revoke behind a dialog: "Revoke the invitation for
  {email}?", "The link stops working. This can't be undone." Nothing pending, no
  section. Until CQR-264 both tables' "Actions" header was `relative`, so its `sr-only` label stayed in
  the scroll box at 375 px.
- **Accepting an invitation looks like signing in** (CQR-239). `Invitations/Accept`
  uses the auth layout: "Create your account", "You were invited as an editor." (a
  viewer, an admin), the email in a read-only field with `autoComplete="username"` so
  password managers save the pair, then Name, Password and Confirm password, and a
  full-width "Create account". The form posts to the page's own URL, so no prop repeats
  the token, and a failed submit clears both passwords. A dead link shows the `Error`
  page: "404 This invitation link is no longer valid. Ask an admin for a new one."
- **Projects read like environments** (CQR-241). Projects sits between Flags and
  Environments in the sidebar for every role. `/projects` lists Name, Key (mono),
  Description and Flags by name; the count, "3 flags", "1 flag" or "0 flags", links to
  `/flags?project={key}` and is `relative` so it wins over the row link. Admins get
  "Create project", rows that open the edit form, and the empty state "No projects
  yet". The forms copy the environment forms: key on create only, then Name and
  Description. Delete opens "Delete {name}?": with flags, "Move or delete what uses it
  first:", the count as a link and Close; without, "This can't be undone.", Cancel and
  "Delete project". A refused delete from the server shows red above the form.
- **The flags list filters by project** (CQR-242). A select, beside the search since CQR-265, shown
  when there are projects or a filter is set, offers "All projects", each project by
  name and "No project"; choosing one visits `/flags?project={key}` or `?project=none`,
  so the view can be shared, and an unknown key stays shown in it. A Project column,
  when there are projects, shows the name or "—". With nothing to list: "No project
  called {key}", "No flags outside a project" or "No flags in {name} yet", each with
  "Show all flags" (or Create flag in a known project, for editors). The flag forms
  add Project after Description, "No project" first, hint "Group it with related
  flags. You can change it later." The flag page shows the project's name under the
  title, linking to its list, or "No project".
- **An SDK connection or API key can be limited to a project** (CQR-243). Both create
  forms add Project after the environment, "All projects" first, hinted as fixed once
  created like the environment. Both lists show a sky badge with a folder icon and the
  project's name beside the environment's badge, wrapping under it on narrow screens;
  an unscoped one shows no badge. The connection page has a Project row, the badge or
  "All projects", and its edit form shows the project as a disabled field. The
  project's delete dialog lists every use, each linking where it's handled: the flag
  count to `/flags?project={key}`, connections to `/sdk-connections` and keys to
  `/api-keys`. The keys table's `sr-only` Actions header is `relative`, as on
  `/users`, so the page fits at 375 px.
- **Saved groups read like projects** (CQR-251). Saved groups sits between Projects and
  Environments in the sidebar for every role, with a user-group icon. `/saved-groups`
  lists Name, Key (mono), Kind ("ID list on `account_id`" or "Conditions") and Size
  ("1,204 IDs", "2 conditions"), every row opening the group's page; editors get
  "Create group" and the empty state names both kinds. One form serves create and
  edit: key, name, description and a Kind select, fixed once created, then either the
  attribute and an IDs box with a live "4 IDs, at most 10,000." that turns red past the
  limit, or the rule form's condition editor. Viewers see the edit page with every
  field disabled and no buttons. "Used by" lists flag and environment with Live and
  Draft badges, each row opening the flag. Delete opens "Delete {name}?": with uses,
  "Remove the rules that use it first:" with each flag linked and Close; without, "No
  rule uses it. This can't be undone." A refused delete from the server shows red
  above the form.
- **Rules pick groups by name** (CQR-253). The rule form's operator select ends with a
  "Saved groups" option group: "is in group", "is not in group", "matches group" and
  "doesn't match group". Their value is a "Group" select of that kind's groups, as
  "Beta testers (5 IDs)" or "Internal staff (1 condition)", starting at "Choose a
  group"; with none of the kind, a line links to Saved groups. Picking an ID group
  fills the attribute, still editable. The `matches` operators hide the attribute and
  the select spans two columns. The flag page reads "If `id` is in group Beta testers
  (5 IDs), serve `true`" and "If the user matches group Internal staff, serve
  `true`", the name a link to the group.
- **Attributes read like saved groups** (CQR-256). Attributes sits after Saved groups
  in the sidebar for every role, with a tag icon. `/attributes` lists Key (mono, with
  an Identifier badge), Type (a badge: string amber, number violet, boolean sky, enum
  teal), Description and Used by ("3 rules, 1 group"), every row opening the
  attribute's page; editors get "Add attribute". The empty state says rules take any
  attribute name until the first is declared. Archived attributes sit below in their
  own table, the key a link, with an Unarchive button for editors. One form serves
  create and edit: key, data type, the values textarea only for an enum ("One per
  line, in the order rules offer them."), description and an Identifier switch. The
  key and type are fixed on edit. The edit page has Archive or Unarchive and, when
  nothing uses the attribute, Delete, which opens "Delete {key}?"; "Used by" counts
  live and draft rules and groups and, for editors, says to archive instead. A
  refused delete from the server shows red above the form. Viewers see every field
  disabled and no buttons.
- **Rules follow the schema** (CQR-257). Once an attribute is declared, a condition's
  Attribute is a select, "plan · enum", starting at "Choose an attribute", with the
  attribute's description under it. The operator select lists only what its type
  allows, and "is in group" only for an identifier. The value follows the type: a
  true or false select, an enum's values in a select or as checkboxes for "is one of"
  and "is none of", a decimal input for a number. "Bucket users by" and an ID group's
  Attribute become a select of identifiers; with none, a line links to Attributes. A
  saved attribute outside the schema stays in the select as "plan_tier · not in the
  schema", and saving names it. On the flag page, such a rule gets an amber line with
  a warning icon: "`plan_tier` isn't in the attribute schema." With no attribute
  declared, or all archived, the forms are free text as before.
- **Test attributes are typed fields** (CQR-258). Once an attribute is declared, Test
  attributes says "Fill in a user's attributes" and shows two tabs, Fields and Edit as
  JSON. Fields is a grid, two columns from `sm`, one beside the results from `xl` and
  two again from `2xl` (CQR-271), of one field per attribute: its key in monospace and
  its type in grey, its description, and a text input, a decimal number input, or a
  select of "Not set" with `true` and `false` or the enum's values. Only filled fields
  are sent, numbers and booleans as JSON. Edit as JSON fills the textarea from the
  fields, for keys the schema lacks. Switching back fills the fields and says "Left in
  the JSON: `plan_tier`. Edit as JSON to send it."; JSON that isn't an object keeps the
  fields and says so. With none declared, or all archived, it's the textarea as before.
- **Dark mode follows the OS.** Catalyst's `dark:` variants handle it, with no toggle.
- **`/` redirects.** Signed-in users go to `/dashboard`, guests to `/login` (CQR-202).
- **The back button can't show admin pages after signing out** (CQR-200). Inertia
  encrypts the history of every page, and signing out clears it. Back after Sign out
  lands on `/login`.

## Dependencies

Installed versions, from `package-lock.json`:

| Package             | Used by                                   | Version          |
|---------------------|-------------------------------------------|------------------|
| `@headlessui/react` | 20 of the 27 components                   | 2.2.10           |
| `clsx`              | 23 of the 27 components                   | 2.1.1            |
| `motion`            | `navbar.tsx` and `sidebar.tsx`, as `motion/react` | 15.0.1, three majors past the kit's tested 12.x. The sidebar's `layoutId` indicator draws with no errors (CQR-200) and slides between Dashboard and Flags in about 0.5 s (CQR-204) |
| `@heroicons/react`  | The app shell's icons, from CQR-200       | 2.2.0            |

## Components for the v1 screens

| Feature                       | Catalyst components                                                   |
|-------------------------------|-----------------------------------------------------------------------|
| 1 Feature flags               | Table, Badge, Input, Pagination, Fieldset, Textarea, Listbox          |
| 2 Environments                | Switch, Description list                                              |
| 3 Targeting rules             | Combobox, Listbox, Input, Button, Divider                             |
| 4 Percentage rollouts         | Input, Text                                                           |
| 5 SDK connections             | Table, Dialog, Alert                                                  |
| 6 Server-side evaluation API  | Table, Dialog, Alert                                                  |
| App shell                     | Sidebar layout, Sidebar, Dropdown, Avatar, Heading, Auth layout       |

## Out of scope

- The kit's JavaScript copy and its Next.js demo app.
- Register and forgot-password pages.
- The stacked layout and navbar. Their files are copied, but the admin uses the sidebar
  layout.

## Tickets

| Ticket  | Step                                       |
|---------|--------------------------------------------|
| CQR-196 | Add the kit's dependencies                 |
| CQR-197 | Copy the components                        |
| CQR-198 | Route links through Inertia, implemented   |
| CQR-199 | Switch the font to Inter, implemented      |
| CQR-200 | Build the sidebar shell, implemented       |
| CQR-201 | Add sign in and sign out, implemented      |
| CQR-202 | Add the dashboard and remove Welcome, implemented in the CQR-200 cycle |
| CQR-204 | List flags at `/flags`, implemented |
| CQR-205 | Show a flag at `/flags/{key}`, implemented |
| CQR-206 | Create a flag, implemented |
| CQR-207 | Edit and delete a flag, implemented |
| CQR-209 | List and create environments, implemented |
| CQR-210 | Edit and delete an environment, implemented |
| CQR-211 | Turn a flag on or off per environment, implemented |
| CQR-212 | Show each flag's environments in the flags list, implemented |
| CQR-215 | Show each environment's rules on the flag page, implemented |
| CQR-216 | Add a targeting rule, implemented |
| CQR-217 | Edit and delete a targeting rule, implemented |
| CQR-218 | Reorder targeting rules, implemented |
| CQR-219 | Test attributes on the flag page, implemented |
| CQR-222 | Set a rollout in the rule form, implemented |
| CQR-223 | Change a rollout's percentage from the flag page, implemented |
| CQR-225 | List and create SDK connections, implemented |
| CQR-226 | Show, rename and delete an SDK connection, implemented |
| CQR-229 | The endpoint row on the connection page, implemented |
| CQR-233 | The SDK snippet on the connection page, implemented |
| CQR-228 | List, create and delete API keys, implemented |
| CQR-232 | The `curl` call in the new-key callout, implemented |
| CQR-235 | Hide what each role can't use, implemented |
| CQR-236 | Protect an environment, and lock it on the flag page, implemented |
| CQR-237 | The users page and its sidebar link, implemented |
| CQR-238 | Invite from the users page, and revoke pending invitations, implemented |
| CQR-239 | The page that accepts an invitation, implemented |
| CQR-241 | The projects pages and their sidebar link, implemented |
| CQR-242 | The project filter, column, form field and flag page link, implemented |
| CQR-243 | The project on connection and key forms, lists and pages, and the delete dialog's uses, implemented |
| CQR-244 | The flag page, its Test attributes and the list's badges read the published revision, no visible change, implemented |
| CQR-245 | The draft banner, Draft and Live tabs, Discard, and the draft wording on the forms, implemented |
| CQR-246 | The review page, Publish and its admin rule, and the published notice, implemented |
| CQR-247 | The history page, Restore, and the live revision link on the flag page, implemented |
| CQR-249 | The audit log page, its sidebar item, and Recent changes on the flag page, implemented |
| CQR-251 | The saved group pages, their sidebar link, and the condition editor shared with the rule form, implemented |
| CQR-253 | The rule form's group operators and select, and the flag page's group sentences, implemented |
| CQR-256 | The attribute pages and their sidebar link, implemented |
| CQR-257 | The typed condition editor, identifier selects and the flag page's schema note, implemented |
| CQR-258 | Test attributes' typed fields and Edit as JSON tab, implemented |
| CQR-259 | The connection page's Payload URL and Stream URL rows, implemented |
| CQR-260 | The snippet's `streaming` and `subscribe`, and the paragraph on Node, implemented |
| CQR-261 | The webhook pages, their admin-only sidebar link, and Rotate, implemented |
| CQR-262 | Send test and the Deliveries table on the webhook page, implemented |
| CQR-263 | The grouped sidebar, the top bar and breadcrumbs, implemented |
| CQR-264 | The page header and the card around each list, implemented |
| CQR-265 | The flag list's search, its Drafts tab and its Active rules column, implemented |
| CQR-266 | The flag page's shared header and its four tabs, implemented |
| CQR-267 | The flag page's Environments and Rules cards, with New and Edited marks, implemented |
| CQR-268 | The default value's select and dialog on the flag page, implemented |
| CQR-269 | The rule dialog on the flag page, in place of the two rule pages, implemented |
| CQR-270 | The review in two columns, with what differs in color and the Publish panel, implemented |
| CQR-271 | The Test tab's results card and the History list beside Recent changes, implemented |
| D1 to D7 | The dashboard's cards, tiles, flags, chart, readers and webhooks, implemented in the `dashboard` cycle, no tickets yet |
