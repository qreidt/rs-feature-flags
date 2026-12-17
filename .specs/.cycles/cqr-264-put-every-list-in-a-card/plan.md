# Plan: Put every list in a card

CQR-264. Planned 2026-12-16. The brief is in [`request.md`](./request.md), the design in
the [redesign plan](../../features/admin-ui/redesign.md).

**Size:** small. Frontend only.

## Approach

### 1. The card

`components/card.tsx`, moved here from CQR-263, has two components:

- `Card`: white with a zinc ring in light mode, white at 2.5% over the page in dark. It
  sets the kit's `--gutter` and pads its sides by it.
- `TableCard`: a `Card` around the kit's `Table` with `bleed`, which the kit made for this:
  the table runs to the card's edges, and its first and last cells keep the gutter. It
  scrolls sideways inside the card. The last row drops its line, since the card has an edge.

`TableCard` is `relative`, so an `sr-only` column header stays inside it. Two pages set that
on the header cell with a comment; they no longer need to.

### 2. The header

`components/page-header.tsx` takes `title`, `description` and an optional `action`. Each
page's line says what the page is for:

| Page            | Line                                                                   |
|-----------------|------------------------------------------------------------------------|
| Projects        | Flags that belong together, like everything in checkout.               |
| Saved groups    | Lists of users that any flag's rules can target by name.               |
| Attributes      | What your apps say about a user, for rules to match on.                |
| Environments    | Where your apps run. Each flag has its own switch and rules in each.   |
| SDK connections | Public keys that let an app read one environment's flags.              |
| API keys        | Secret keys that let a backend evaluate flags in one environment.      |
| Webhooks        | Signed messages to other systems when flags or saved groups change.    |
| Users           | Who can sign in, and what each of them can change.                     |
| Audit log       | Every change made in the admin, newest first.                          |

The create buttons get a plus icon, as on the canvas.

### 3. The audit log

It's a list, not a table, so it goes in a plain `Card`.

## Tests

No logic changes, and the repo has no DOM tests, so the browser check covers this ticket:
each list at both widths, with the widths of the page and its tables measured.
