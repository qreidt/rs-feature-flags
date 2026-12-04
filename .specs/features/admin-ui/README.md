# Admin UI feature

## Status

**Partly implemented.** Specified in the Catalyst integration plan and tracked as
CQR-196 to CQR-202.

- **Implemented, CQR-196 and CQR-197:** the kit's dependencies and its 27 components in
  `resources/js/components/catalyst/`, built in the cycle
  [`cqr-196-catalyst-ui-kit-dependencies`](../../.cycles/cqr-196-catalyst-ui-kit-dependencies/).
  On branch `feat/add-catalyst-ui-kit-dependencies`, not merged. No page renders a
  component yet.
- **Intended, CQR-198 to CQR-202:** Inertia links, the Inter font, the sidebar shell,
  sign in and out, and the dashboard.

## Goal

The web admin where people sign in and manage flags, environments, keys and rules. It is
built from Catalyst, the Tailwind Plus application UI kit, rendered as Inertia pages.

## Design decisions

- **The kit is copied, not installed.** Catalyst ships as `.tsx` files. They live in
  `resources/js/components/catalyst/`, apart from the app's own components.
- **The kit stays close to how it ships.** Formatting to the repo's style is allowed.
  Every other change to a kit file is recorded as an as-built delta in the cycle that made
  it. `link.tsx` is the one planned change.
- **Kit files pass the repo's lint, no ignores.** `vp check` lints with `denyWarnings`.
  The kit tripped it twice, and both fixes are type-only:
  - `input.tsx`: `DateType` is a literal union. In the kit it collapsed to `string`, so
    the `type` prop accepted any string.
  - `pagination.tsx`: `PaginationPage` children are `string | number`, since they are
    interpolated into the aria-label.

  Details are in the cycle's
  [as-built notes](../../.cycles/cqr-196-catalyst-ui-kit-dependencies/plan.md#as-built-notes).
- **Links go through Inertia.** `link.tsx` wraps Inertia's `Link` inside Headless UI's
  `DataInteractive` (CQR-198).
- **Inter is the font,** with the `cv11` feature, as in the kit's demo (CQR-199).
- **A sidebar layout is the shell.** The nav holds Dashboard, Flags, Environments, SDK
  connections and API keys. The demo's team switcher returns with projects in v2
  (CQR-200).
- **No public sign-up.** The first admin comes from a seeder or a console command
  (CQR-201).
- **Dark mode follows the OS.** Catalyst's `dark:` variants handle it, with no toggle.
- **`/` redirects.** Signed-in users go to `/dashboard`, guests to `/login` (CQR-202).

## Dependencies

Installed versions, from `package-lock.json`:

| Package             | Used by                                   | Version          |
|---------------------|-------------------------------------------|------------------|
| `@headlessui/react` | 20 of the 27 components                   | 2.2.10           |
| `clsx`              | 23 of the 27 components                   | 2.1.1            |
| `motion`            | `navbar.tsx` and `sidebar.tsx`, as `motion/react` | 15.0.1, three majors past the kit's tested 12.x. The imports type-check. The `layoutId` indicator animation is checked in CQR-200 |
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
| CQR-198 | Route links through Inertia                |
| CQR-199 | Switch the font to Inter                   |
| CQR-200 | Build the sidebar shell                    |
| CQR-201 | Add sign in and sign out                   |
| CQR-202 | Add the dashboard and remove Welcome       |
