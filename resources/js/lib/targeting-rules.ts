import type { Condition, Evaluation, Operator, TargetingRule } from '@/types';

/** A piece of a sentence. Code parts are the admin's own words: attribute names and values. */
export type SentencePart = { text: string; code: boolean };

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
};

export function describeCondition({ attribute, operator, values }: Condition): SentencePart[] {
    const listed = values.flatMap((value, index) => [
        ...(index > 0 ? [{ text: ', ', code: false }] : []),
        { text: value, code: true },
    ]);

    return [{ text: attribute, code: true }, { text: ` ${operatorWords[operator]} `, code: false }, ...listed];
}

/** Who among a rule's matching users gets its value, such as "25% of users by `id`". */
export function describeRollout(percentage: number, hashAttribute: string): SentencePart[] {
    return [
        { text: `${percentage}% of users by `, code: false },
        { text: hashAttribute, code: true },
    ];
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
