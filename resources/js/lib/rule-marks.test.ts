import { describe, expect, it } from 'vite-plus/test';

import type { TargetingRule } from '@/types';

import { ruleMark } from './rule-marks';

const rule = (changes: Partial<TargetingRule> = {}): TargetingRule => ({
    id: 1,
    flag_environment_id: 1,
    origin_id: 7,
    position: 1,
    description: 'Beta testers',
    conditions: [{ attribute: 'country', operator: 'in', values: ['BR', 'PT'] }],
    rollout_percentage: 25,
    hash_attribute: 'id',
    value: true,
    created_at: '2026-12-05T00:00:00Z',
    updated_at: '2026-12-05T00:00:00Z',
    ...changes,
});

describe('ruleMark', () => {
    it('is New for a rule the live revision lacks', () => {
        expect(ruleMark(rule(), [])).toBe('New');
        expect(ruleMark(rule(), [rule({ origin_id: 8 })])).toBe('New');
    });

    it.each<[string, Partial<TargetingRule>]>([
        ['description', { description: null }],
        ['conditions', { conditions: [{ attribute: 'country', operator: 'in', values: ['BR'] }] }],
        ['value', { value: false }],
        ['percentage', { rollout_percentage: 50 }],
        ['rollout, turned off', { rollout_percentage: null }],
        ['bucketing attribute', { hash_attribute: 'account_id' }],
    ])('is Edited for another %s', (_, changes) => {
        expect(ruleMark(rule(changes), [rule()])).toBe('Edited');
    });

    it.each<[string, Partial<TargetingRule>, Partial<TargetingRule>]>([
        ['the draft only copied it', { id: 2, flag_environment_id: 2, updated_at: '2026-12-06T00:00:00Z' }, {}],
        ['it only moved', { position: 3 }, {}],
        [
            'only an attribute no rollout reads differs',
            { rollout_percentage: null, hash_attribute: 'account_id' },
            { rollout_percentage: null },
        ],
    ])('is nothing when %s', (_, draft, live) => {
        expect(ruleMark(rule(draft), [rule(live)])).toBeNull();
    });
});
