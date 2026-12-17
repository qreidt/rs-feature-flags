# Plan: Group the sidebar and add a top bar

CQR-263. Planned 2026-12-16. The brief is in [`request.md`](./request.md), the design in
the [redesign plan](../../features/admin-ui/redesign.md).

**Size:** medium. Frontend only.

## What changes

| Area           | Today                                            | After this cycle                                   |
|----------------|--------------------------------------------------|----------------------------------------------------|
| Frame          | The kit's `SidebarLayout`: a rounded panel beside the sidebar | `layouts/app-frame.tsx`: sidebar, top bar and page, split by lines |
| Sidebar        | Eleven links in one list, the account in its footer | The same links in four groups, no footer          |
| Top bar        | Phones only, with the menu button and account     | Every width, with breadcrumbs and the account     |
| Way back       | A `BackLink` above 23 pages' headings             | The breadcrumbs                                    |

## Approach

### 1. The navigation as data

`lib/navigation.ts` holds the groups: each has an optional name and its items, with their
href, icon and ability. Two pure functions read it, with Vitest rows:

- `visibleGroups(can)` drops the items the user can't see, then the groups left empty.
- `currentItem(url)` finds the item a URL belongs to. `/invitations/create` belongs to
  Users, which no item says today, so an item may name another path it covers.

### 2. Crumbs

The first crumb is always the current sidebar item, so the layout works it out from the
URL. A page names only what comes after: nothing on a list, "Create flag" on its form, the
flag's key and "Edit" on the edit page. `lib/crumbs.ts` has the `Crumb` type and
`crumbs(...)`, which a page passes as its layout's props:

    Edit.layout = ({ flag }: EditProps) => [AppLayout, crumbs(flagCrumb(flag), { name: 'Edit' })];

Inertia calls that function with the page's props on both the server and the client. The
helper is there because Inertia doesn't type a layout's props.

`components/breadcrumbs.tsx` renders them in a `nav` with a list: links for all but the
last, which has `aria-current="page"`. Keys are in mono. A long name truncates rather than
push the account menu off a phone.

### 3. The frame

`layouts/app-frame.tsx` replaces the kit's `SidebarLayout`: a fixed sidebar from `lg` up,
the kit's dialog drawer below it, a top bar with a line under it, and the page at
`max-w-6xl`. It uses the kit's `Sidebar`, `Navbar` and `Dropdown` parts, so no kit file
changes. The current item also gets a background, as on the canvas.

The account menu moves to the top bar with the name beside the avatar, and the email goes
into the menu, above Sign out.

### 4. The card waits

The ticket lists `components/card.tsx` here. Nothing on these pages would use it, so it
comes with CQR-264, where every list does.

## Tests

| File                     | Test                                                          |
|--------------------------|---------------------------------------------------------------|
| `lib/navigation.test.ts` | An admin sees four groups; a viewer doesn't see Webhooks or Users, and keeps Admin with Audit log |
| `lib/navigation.test.ts` | A group with no visible items is dropped                       |
| `lib/navigation.test.ts` | The current item for a list, a nested page, a query, `/invitations/create`, and a path that only starts like one |

## Risks

- **Layout functions and minifiers.** Inertia tells a layout function from a component by
  whether it's an arrow function. The production build has to keep arrows, so the check
  includes `npm run build` and a page from it.
- **Reading the first crumb from the URL.** A page outside the navigation would get no
  first crumb. Every signed-in page is under one today.
