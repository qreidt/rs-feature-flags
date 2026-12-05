import type { Condition, Operator } from '@/types';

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
