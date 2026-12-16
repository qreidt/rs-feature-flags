# Plan: Show environments and rules as cards

CQR-267. Planned 2026-12-16. The brief is in [`request.md`](./request.md), the design in
the [redesign plan](../../features/admin-ui/redesign.md).

**Size:** large, all in the frontend. Three slices that each leave the page working: the
two cards, then the rule cards inside the second, then the New and Edited marks.

## Approach

### 1. Two cards

- `components/environments-card.tsx`: a tile per environment, side by side when there's
  room, each with the switch or, for those who can't change it, its On or Off badge.
- `components/rules-card.tsx`: a tab per environment, then that environment's rules and the
  default value. The open tab is the card's own state. Every change on the page is a visit
  that keeps state, so the tab stays.
- `components/tabs.tsx` wraps Headless UI's tabs in the look `LinkTabs` has, so arrow keys
  work. The Fields and Edit as JSON tabs of the Test page use it too, in place of their own
  copy of the same look.
- `components/flag-value.tsx`: a boolean with a green or zinc dot, a string or number as
  code, JSON as a code block. A rule's value and the default value both use it.
- The Default value section goes. The last row of the Rules card has it, in every
  environment's tab and when there are no environments.

### 2. Rule cards

- `components/rule-card.tsx`: the number, the title, the If, And, Serve and To lines, the
  schema warning, and the move and Edit buttons. The first rule's Move up and the last
  one's Move down are disabled, where today they are invisible.
- Cards are keyed by `origin_id`. A first change opens a draft whose rules have new ids, and
  the card has to survive that.
- `describeCondition` takes how many values to show. The rule card passes four. The review
  passes nothing and shows them all until CQR-270.
- `ruleTitle(rule)`: the description, or "Everyone" for a rule with no conditions, or "No
  description".
- `percentageOf(text)`: the typed percentage, or null when the server would refuse it. The
  bar follows it. The server still validates and words the error.
- Enter in an unchanged percentage does nothing. Today's Save sends it and opens a draft
  that changes nothing.

### 3. Marks

- `lib/rule-marks.ts` has `ruleMark(rule, liveRules)`. It compares what the server's `diff`
  compares: description, conditions, value and rollout. `sentenceOf` moves from the
  component to `lib/targeting-rules.ts` for it.
- Marks show only while the page shows a draft.

## Tests

| File                           | Test                                                                    |
|--------------------------------|-------------------------------------------------------------------------|
| `lib/targeting-rules.test.ts`  | Four values and "and N more", exactly four left alone, all without a limit |
| `lib/targeting-rules.test.ts`  | `ruleTitle` and `percentageOf`                                          |
| `lib/rule-marks.test.ts`       | New, Edited for each compared part, and nothing for a move, a new row id, or a hash attribute no rollout reads |

## Risks

- **The add and edit pages return to the first tab.** They are pages of their own until
  CQR-269 makes them a dialog, so the open tab is lost there. No work goes into that here.
- **A cut list hides values from viewers.** Editors see them all in the rule form. A viewer
  has the group, the count and the past revisions. The decision stands, and the PR says so.
