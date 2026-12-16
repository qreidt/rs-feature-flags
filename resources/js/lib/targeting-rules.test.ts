import { describe, expect, it } from 'vite-plus/test';

import type { Evaluation, GroupKind, GroupSummary, Operator, TargetingRule } from '@/types';

import {
    describeCondition,
    describeReason,
    describeRollout,
    groupKindOf,
    percentageOf,
    readsAttribute,
    ruleTitle,
    type SentencePart,
    valuesFromText,
    valuesText,
} from './targeting-rules';

// Backticks mark code parts, as the ticket writes the sentences, and links read as Markdown.
const written = (parts: SentencePart[]) =>
    parts.map(({ text, code, href }) => (code ? `\`${text}\`` : href ? `[${text}](${href})` : text)).join('');

const group = (key: string, name: string, kind: GroupKind, size: number): GroupSummary => ({
    id: 1,
    key,
    name,
    description: null,
    kind,
    attribute: 'id',
    id_count: kind === 'ids' ? size : 0,
    condition_count: kind === 'conditions' ? size : 0,
});

const groups = [
    group('beta-testers', 'Beta testers', 'ids', 5),
    group('solo', 'Solo', 'ids', 1),
    group('everyone-big', 'Everyone big', 'ids', 10_000),
    group('internal-staff', 'Internal staff', 'conditions', 1),
];

describe('describeCondition', () => {
    it.each<[Operator, string, string[], string]>([
        ['equals', 'country', ['BR'], '`country` is `BR`'],
        ['not_equals', 'plan', ['free'], '`plan` is not `free`'],
        ['in', 'country', ['BR', 'PT'], '`country` is one of `BR`, `PT`'],
        ['not_in', 'country', ['US', 'CA', 'MX'], '`country` is none of `US`, `CA`, `MX`'],
        ['contains', 'email', ['@acme.com'], '`email` contains `@acme.com`'],
        ['greater_than', 'age', ['17'], '`age` is greater than `17`'],
        ['greater_than_or_equal', 'seats', ['10'], '`seats` is at least `10`'],
        ['less_than', 'build', ['420'], '`build` is less than `420`'],
        ['less_than_or_equal', 'score', ['2.5'], '`score` is at most `2.5`'],
    ])('%s reads %#', (operator, attribute, values, sentence) => {
        expect(written(describeCondition({ attribute, operator, values }))).toBe(sentence);
    });
});

describe('describeCondition with a limit', () => {
    const ids = (count: number) => Array.from({ length: count }, (_, index) => `u${index + 1}`);

    it.each([
        [4, '`id` is one of `u1`, `u2`, `u3`, `u4`'],
        [5, '`id` is one of `u1`, `u2`, `u3`, `u4` and 1 more'],
        [204, '`id` is one of `u1`, `u2`, `u3`, `u4` and 200 more'],
        [5004, '`id` is one of `u1`, `u2`, `u3`, `u4` and 5,000 more'],
    ])('shows four of %i values', (count, sentence) => {
        const condition = { attribute: 'id', operator: 'in' as const, values: ids(count) };

        expect(written(describeCondition(condition, [], 4))).toBe(sentence);
    });

    it('shows them all without one', () => {
        const parts = describeCondition({ attribute: 'id', operator: 'in', values: ids(204) });

        expect(parts.filter((part) => /^u\d+$/.test(part.text))).toHaveLength(204);
    });
});

describe('ruleTitle', () => {
    const country = { attribute: 'country', operator: 'equals' as const, values: ['BR'] };

    it.each([
        ['its description', { description: 'Beta testers', conditions: [country] }, 'Beta testers'],
        ['everyone, with no conditions', { description: null, conditions: [] }, 'Everyone'],
        ['that it has none', { description: null, conditions: [country] }, 'No description'],
    ])('is %s', (_, rule, title) => {
        expect(ruleTitle(rule)).toBe(title);
    });
});

describe('percentageOf', () => {
    it.each([
        ['0', 0],
        ['25', 25],
        ['100', 100],
        ['', null],
        ['101', null],
        ['2.5', null],
        ['-1', null],
        ['025', null],
        ['1e1', null],
    ])('reads %j as %j', (text, percentage) => {
        expect(percentageOf(text)).toBe(percentage);
    });
});

describe('describeCondition with groups', () => {
    it.each<[Operator, string, string, string]>([
        ['in_group', 'id', 'beta-testers', '`id` is in group [Beta testers](/saved-groups/beta-testers/edit) (5 IDs)'],
        ['not_in_group', 'account_id', 'solo', '`account_id` is not in group [Solo](/saved-groups/solo/edit) (1 ID)'],
        [
            'in_group',
            'id',
            'everyone-big',
            '`id` is in group [Everyone big](/saved-groups/everyone-big/edit) (10,000 IDs)',
        ],
        [
            'matches_group',
            '',
            'internal-staff',
            'the user matches group [Internal staff](/saved-groups/internal-staff/edit)',
        ],
        [
            'not_matches_group',
            '',
            'internal-staff',
            "the user doesn't match group [Internal staff](/saved-groups/internal-staff/edit)",
        ],
        ['in_group', 'id', 'old-testers', '`id` is in group `old-testers`'],
        ['matches_group', '', 'old-staff', 'the user matches group `old-staff`'],
        ['in_group', 'id', 'internal-staff', '`id` is in group `internal-staff`'],
    ])('%s %s %s reads %#', (operator, attribute, key, sentence) => {
        expect(written(describeCondition({ attribute, operator, values: [key] }, groups))).toBe(sentence);
    });
});

describe('groupKindOf', () => {
    it.each<[Operator, GroupKind | null, boolean]>([
        ['in_group', 'ids', true],
        ['not_in_group', 'ids', true],
        ['matches_group', 'conditions', false],
        ['not_matches_group', 'conditions', false],
        ['in', null, true],
    ])('%s names %s, reading its attribute: %s', (operator, kind, reads) => {
        expect(groupKindOf(operator)).toBe(kind);
        expect(readsAttribute(operator)).toBe(reads);
    });
});

describe('describeRollout', () => {
    it.each<[number, string, string]>([
        [25, 'id', '25% of users by `id`'],
        [0, 'id', '0% of users by `id`'],
        [100, 'company_id', '100% of users by `company_id`'],
    ])('%i%% by %s reads %j', (percentage, hashAttribute, sentence) => {
        expect(written(describeRollout(percentage, hashAttribute))).toBe(sentence);
    });
});

describe('valuesFromText', () => {
    it.each<[Operator, string, string[]]>([
        ['in', 'BR\nPT\nAO', ['BR', 'PT', 'AO']],
        ['in', ' BR \n\n  PT\r\n', ['BR', 'PT']],
        ['not_in', 'US', ['US']],
        ['in', '\n \n', []],
        ['equals', ' pro ', ['pro']],
        ['equals', '', []],
        ['greater_than', '2.5', ['2.5']],
    ])('%s from %j gives %j', (operator, text, values) => {
        expect(valuesFromText(operator, text)).toEqual(values);
    });
});

describe('valuesText', () => {
    it.each<[Operator, string[], string]>([
        ['in', ['BR', 'PT'], 'BR\nPT'],
        ['not_in', [], ''],
        ['equals', ['pro'], 'pro'],
        ['contains', [], ''],
    ])('%s of %j shows %j', (operator, values, text) => {
        expect(valuesText(operator, values)).toBe(text);
    });
});

describe('describeReason', () => {
    // A copy in a later revision: its own id, its first version's origin.
    const rule = (origin_id: number) => ({ id: origin_id + 100, origin_id }) as TargetingRule;
    const rules = [rule(7), rule(4), rule(9)];

    it.each<[Evaluation, string]>([
        [{ environment_id: 1, value: null, reason: 'off' }, 'Off'],
        [{ environment_id: 1, value: false, reason: 'default' }, 'Default value'],
        [{ environment_id: 1, value: true, reason: 'rule', rule_id: 7 }, 'Rule 1'],
        [{ environment_id: 1, value: true, reason: 'rule', rule_id: 9 }, 'Rule 3'],
        [{ environment_id: 1, value: true, reason: 'rule', rule_id: 5 }, 'A rule'],
        [{ environment_id: 1, value: true, reason: 'rule', rule_id: 107 }, 'A rule'],
    ])('%j reads %j', (evaluation, text) => {
        expect(describeReason(evaluation, rules)).toBe(text);
    });
});
