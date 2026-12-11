import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vite-plus/test';

import { type Attributes, bucket, evaluate, type FlagDefinition } from './evaluate.js';

/** The fixtures `cargo test` runs too, so both sides agree on every case. */
function fixture<T>(name: string): T {
    return JSON.parse(readFileSync(new URL(`../../tests/fixtures/${name}`, import.meta.url), 'utf8')) as T;
}

type Case = { name: string; flag: FlagDefinition; attributes: Attributes; expected: unknown };
type BucketCase = { key: string; value: string; bucket: number };

/** The SDK learns saved groups in CQR-254. Until then it skips the cases that use them. */
const usesGroups = ({ flag, ...input }: Case) =>
    'saved_groups' in input ||
    flag.rules.some((rule) => rule.conditions.some((condition) => condition.operator.endsWith('_group')));

describe('evaluate', () => {
    const cases = fixture<Case[]>('evaluation-cases.json').filter((input) => !usesGroups(input));

    it('has cases', () => {
        expect(cases.length).toBeGreaterThan(0);
    });

    it.each(cases)('$name', ({ flag, attributes, expected }) => {
        expect(evaluate(flag, attributes)).toEqual(expected);
    });

    // Matches any attribute with text.
    const flag: FlagDefinition = {
        key: 'checkout-redesign',
        enabled: true,
        default_value: false,
        rules: [{ id: 1, conditions: [{ attribute: 'country', operator: 'contains', values: [''] }], value: true }],
    };

    it('reads an own attribute', () => {
        expect(evaluate(flag, { country: 'BR' })).toEqual({ value: true, reason: 'rule', rule_id: 1 });
    });

    it('reads only own attributes, as JSON would send them', () => {
        expect(evaluate(flag, Object.create({ country: 'BR' }) as Attributes)).toEqual({
            value: false,
            reason: 'default',
        });
    });

    it.each([Number.NaN, Number.POSITIVE_INFINITY, undefined])('%s has no text, as JSON would drop it', (value) => {
        expect(evaluate(flag, { country: value })).toEqual({ value: false, reason: 'default' });
    });

    it('falls through two rollouts to the default', () => {
        const outside: FlagDefinition = {
            key: 'checkout-redesign',
            enabled: true,
            default_value: 'default',
            rules: [
                { id: 1, conditions: [], rollout: { percentage: 1, hash_attribute: 'id' }, value: 'first' },
                { id: 2, conditions: [], rollout: { percentage: 1, hash_attribute: 'id' }, value: 'second' },
            ],
        };

        // u_8121 is in bucket 102, outside 1% (buckets 0 to 99).
        expect(evaluate(outside, { id: 'u_8121' })).toEqual({ value: 'default', reason: 'default' });
    });
});

describe('bucket', () => {
    const cases = fixture<BucketCase[]>('bucket-cases.json');

    it('has cases', () => {
        expect(cases.length).toBeGreaterThan(0);
    });

    it.each(cases)('$key:$value is in bucket $bucket', ({ key, value, bucket: expected }) => {
        expect(bucket(key, value)).toBe(expected);
    });
});
