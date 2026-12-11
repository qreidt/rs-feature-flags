import { describe, expect, it } from 'vite-plus/test';

import type { Evaluation, GroupKind, Operator, TargetingRule } from '@/types';

import {
    describeCondition,
    describeReason,
    describeRollout,
    groupKindOf,
    readsAttribute,
    type SentencePart,
    valuesFromText,
    valuesText,
} from './targeting-rules';

// Backticks mark code parts, as the ticket writes the sentences.
const written = (parts: SentencePart[]) => parts.map(({ text, code }) => (code ? `\`${text}\`` : text)).join('');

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
