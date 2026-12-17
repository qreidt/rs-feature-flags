import { groupSize } from '@/lib/saved-groups';
import type { Condition, Evaluation, GroupKind, GroupSummary, Operator, TargetingRule } from '@/types';

/**
 * A piece of a sentence. Code parts are the admin's own words: attribute names and values. A part
 * with `href` links there, such as a group's name to its page. A `changed` part is one that the
 * rule's other version doesn't have, when two are compared.
 */
export type SentencePart = { text: string; code: boolean; href?: string; changed?: boolean };

export const operatorWords: Record<Operator, string> = {
    equals: 'is',
    not_equals: 'is not',
    in: 'is one of',
    not_in: 'is none of',
    contains: 'contains',
    greater_than: 'is greater than',
    greater_than_or_equal: 'is at least',
    less_than: 'is less than',
    less_than_or_equal: 'is at most',
    in_group: 'is in group',
    not_in_group: 'is not in group',
    matches_group: 'matches group',
    not_matches_group: "doesn't match group",
};

/** The kind of group a group operator's value names, or `null` for the other operators. */
export function groupKindOf(operator: Operator): GroupKind | null {
    if (operator === 'in_group' || operator === 'not_in_group') {
        return 'ids';
    }
    if (operator === 'matches_group' || operator === 'not_matches_group') {
        return 'conditions';
    }

    return null;
}

/** Whether a condition reads its own attribute. A condition group's conditions name their own. */
export function readsAttribute(operator: Operator): boolean {
    return groupKindOf(operator) !== 'conditions';
}

/**
 * A condition as the flag page reads it. A group operator names the group from `groups`, linked,
 * with an ID group's size. A key `groups` doesn't hold, such as an old revision's deleted group,
 * reads as the key. A list longer than `limit` ends with how many more it has.
 */
export function describeCondition(condition: Condition, groups: GroupSummary[] = [], limit = Infinity): SentencePart[] {
    const { attribute, operator, values } = condition;
    const kind = groupKindOf(operator);
    const words = { text: ` ${operatorWords[operator]} `, code: false };

    if (kind) {
        const key = values[0] ?? '';
        const group = groups.find((candidate) => candidate.key === key && candidate.kind === kind);
        const subject = kind === 'ids' ? { text: attribute, code: true } : { text: 'the user', code: false };
        const named = group
            ? [
                  { text: group.name, code: false, href: `/saved-groups/${group.key}/edit` },
                  ...(kind === 'ids' ? [{ text: ` (${groupSize(group)})`, code: false }] : []),
              ]
            : [{ text: key, code: true }];

        return [subject, words, ...named];
    }

    const listed = values
        .slice(0, limit)
        .flatMap((value, index) => [...(index > 0 ? [{ text: ', ', code: false }] : []), { text: value, code: true }]);
    const more = values.length - limit;

    return [
        { text: attribute, code: true },
        words,
        ...listed,
        ...(more > 0 ? [{ text: ` and ${more.toLocaleString('en-US')} more`, code: false }] : []),
    ];
}

/** Who among a rule's matching users gets its value, such as "25% of users by `id`". */
export function describeRollout(percentage: number, hashAttribute: string): SentencePart[] {
    return [
        { text: `${percentage}% of users by `, code: false },
        { text: hashAttribute, code: true },
    ];
}

/** What a rule is called on its card. */
export function ruleTitle({ description, conditions }: Pick<TargetingRule, 'description' | 'conditions'>): string {
    return description ?? (conditions.length === 0 ? 'Everyone' : 'No description');
}

/** The whole number from 0 to 100 that someone typed, or null for text the server would refuse. */
export function percentageOf(text: string): number | null {
    return /^(?:100|[1-9]?\d)$/.test(text) ? Number(text) : null;
}

export function takesList(operator: Operator): boolean {
    return operator === 'in' || operator === 'not_in';
}

/** What a condition's values input shows: one value per line for `in` and `not_in`, else the one value. */
export function valuesText(operator: Operator, values: string[]): string {
    return takesList(operator) ? values.join('\n') : (values[0] ?? '');
}

/** The inverse of `valuesText`: the lines, trimmed, without blank ones. */
export function valuesFromText(operator: Operator, text: string): string[] {
    const lines = takesList(operator) ? text.split('\n') : [text];

    return lines.map((line) => line.trim()).filter((line) => line !== '');
}

/** Why an environment serves its value, numbering a rule by its place in `rules`, as the page lists them. */
export function describeReason({ reason, rule_id }: Evaluation, rules: TargetingRule[]): string {
    if (reason === 'off') {
        return 'Off';
    }
    if (reason === 'default') {
        return 'Default value';
    }

    // Evaluations name a rule by its origin, which outlives the copies each revision makes.
    const index = rules.findIndex((rule) => rule.origin_id === rule_id);

    return index === -1 ? 'A rule' : `Rule ${index + 1}`;
}
