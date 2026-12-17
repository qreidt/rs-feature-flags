# Plan: Review a draft in two columns

CQR-270. Planned 2026-12-16. The brief is in [`request.md`](./request.md), the design in
the [redesign plan](../../features/admin-ui/redesign.md).

**Size:** medium. Two slices: how the changes read, on the review and on a past revision's
page, then the review's second column.

## Approach

### 1. How the changes read

- `lib/revision-changes.ts` gets `describeRule(rule, groups, against)`, a rule's sentence as
  parts. With `against`, the rule's other version, it flags the parts that version doesn't
  have. Conditions pair up by being equal, then by attribute and operator, then by attribute,
  so an edited list colors the values that came or went and not the whole condition.
- A list puts its changed values first, all of them, and cuts the unchanged ones to four and
  "and 96 more". An added or removed rule shows every value, since all of them are new or
  gone. A moved rule cuts to four.
- `Parts` renders a flagged part in the `Before` or `After` style: red and struck through, or
  green and bold, so color isn't the only sign.
- An edited description is its own before and after. Today an edit to the description alone
  shows the same sentence twice.
- `Change::Rollout` carries its rule, as the other rule changes do, so the review can name it.
  `rolloutNote` says who stays: "Everyone already in the rollout stays in it." when it grows
  with the same attribute, "Some users who get this value now will lose it." when it shrinks,
  and that users are split again when the attribute changes.
- `components/revision-changes.tsx` becomes one card: a title with the count, a group per
  environment that changes, and one line for the rest. `Flags/Draft` and
  `Flags/Revisions/Show` pass every saved group, so rules name theirs.

### 2. The second column

- `DraftReview` gains `reaches`, the keys of `Review::reaching`, and `live`, who published the
  live revision and when. `review` already loads both, apart from the publisher's name.
- `Flags/Draft` is a grid from `xl` up: the changes, then the Publish panel on the right, then
  Activity under the changes. In that order, a phone has the panel right after the changes.
- The panel says what the draft reaches. Then it has the comment, Publish and Discard. An
  editor who can't publish sees the reason and a disabled Publish with no comment field, and
  an empty draft says there's nothing to publish. Viewers have no panel.

## Tests

| File                                         | Test                                              |
|----------------------------------------------|---------------------------------------------------|
| `resources/js/lib/revision-changes.test.ts`  | `describeRule`: flagged values, operators, attributes, groups, values and rollouts, in both directions; a changed value past the fourth; cuts only unchanged values |
| `resources/js/lib/revision-changes.test.ts`  | `rolloutNote` for each case, and the sentence for what a draft reaches |
| `tests/revision_diff.rs`                     | A rollout change holds its rule                   |
| `tests/flag_revisions.rs`                    | The review and a past revision's page list the saved groups |
| `tests/flag_revisions.rs`                    | The review names what it reaches, and the live revision's publisher, or none for a first revision |

## Risks

- **A wide list of new values.** A new rule with a hundred IDs shows them all. That's what the
  reviewer is about to publish, and the page wraps them.
- **Pairing conditions.** Two conditions on one attribute and operator pair in order, so
  removing the first of two colors more than it has to. It never hides a difference.
