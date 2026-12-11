import { describe, expect, it } from 'vite-plus/test';

import type { Attribute, Condition, Operator } from '@/types';

import { describeUse, strayAttributes } from './attributes';

describe('describeUse', () => {
    it.each<[number, number, string]>([
        [0, 0, ''],
        [1, 0, '1 rule'],
        [3, 0, '3 rules'],
        [0, 1, '1 group'],
        [0, 2, '2 groups'],
        [3, 1, '3 rules, 1 group'],
        [1204, 0, '1,204 rules'],
    ])('reads %i rules and %i groups as %j', (rules, groups, words) => {
        expect(describeUse({ rules, groups })).toBe(words);
    });
});

const declared = (key: string): Attribute => ({
    id: 1,
    key,
    data_type: 'string',
    enum_values: [],
    description: null,
    identifier: false,
    archived: false,
    created_at: '2026-12-11T10:00:00Z',
    updated_at: '2026-12-11T10:00:00Z',
});

const on = (attribute: string, operator: Operator = 'equals'): Condition => ({ attribute, operator, values: ['x'] });

describe('strayAttributes', () => {
    const schema = [declared('id'), declared('country'), declared('plan')];

    it.each<[string, Condition[], number | null, string, Attribute[], string[]]>([
        ['an empty schema names nothing', [on('plan_tier')], 25, 'user_id', [], []],
        ['declared attributes', [on('country'), on('plan')], 25, 'id', schema, []],
        ['an undeclared condition', [on('country'), on('plan_tier')], null, 'id', schema, ['plan_tier']],
        ['each key once, in order', [on('b'), on('a'), on('b')], null, 'id', schema, ['b', 'a']],
        ['a condition group reads no attribute', [on('', 'matches_group')], null, 'id', schema, []],
        ['an ID group reads its attribute', [on('account_id', 'in_group')], null, 'id', schema, ['account_id']],
        ["a rollout's hash attribute", [on('country')], 25, 'user_id', schema, ['user_id']],
        ['a hash attribute without a rollout', [on('country')], null, 'user_id', schema, []],
        ['a hash attribute already named', [on('user_id')], 25, 'user_id', schema, ['user_id']],
    ])('%s', (_, conditions, rollout_percentage, hash_attribute, attributes, keys) => {
        expect(strayAttributes({ conditions, rollout_percentage, hash_attribute }, attributes)).toEqual(keys);
    });
});
