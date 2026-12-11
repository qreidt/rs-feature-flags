import { describe, expect, it } from 'vite-plus/test';

import type { Attribute, DataType } from '@/types';

import { attributesFromFields, fieldsFromAttributes } from './test-attributes';

const declared = (key: string, data_type: DataType, enum_values: string[] = []): Attribute => ({
    id: 1,
    key,
    data_type,
    enum_values,
    description: null,
    identifier: false,
    archived: false,
    created_at: '2026-12-11T10:00:00Z',
    updated_at: '2026-12-11T10:00:00Z',
});

const schema = [
    declared('country', 'string'),
    declared('age', 'number'),
    declared('beta', 'boolean'),
    declared('plan', 'enum', ['free', 'pro', 'enterprise']),
];

describe('attributesFromFields', () => {
    it.each<[string, Record<string, string>, Record<string, unknown>]>([
        ['nothing filled', {}, {}],
        ['a string as its text', { country: 'BR' }, { country: 'BR' }],
        ['a string trimmed', { country: '  BR ' }, { country: 'BR' }],
        ['a blank field left out', { country: '   ' }, {}],
        ['a number as a number', { age: '30' }, { age: 30 }],
        ['a number with decimals', { age: '30.5' }, { age: 30.5 }],
        ['a number that is not one left out', { age: 'thirty' }, {}],
        ['a boolean true', { beta: 'true' }, { beta: true }],
        ['a boolean false', { beta: 'false' }, { beta: false }],
        ['a boolean not set left out', { beta: '' }, {}],
        ['an enum as its value', { plan: 'pro' }, { plan: 'pro' }],
        ['an enum not set left out', { plan: '' }, {}],
        ['a key outside the schema left out', { plan_tier: 'gold' }, {}],
        [
            'every type at once, in schema order',
            { plan: 'free', beta: 'true', age: '18', country: 'PT' },
            { country: 'PT', age: 18, beta: true, plan: 'free' },
        ],
    ])('sends %s', (_, fields, attributes) => {
        expect(attributesFromFields(schema, fields)).toStrictEqual(attributes);
    });

    it('keeps the schema order', () => {
        const attributes = attributesFromFields(schema, { plan: 'pro', country: 'BR' });

        expect(Object.keys(attributes)).toStrictEqual(['country', 'plan']);
    });
});

describe('fieldsFromAttributes', () => {
    it.each<[string, Record<string, unknown>, Record<string, string>, Record<string, unknown>]>([
        ['nothing', {}, {}, {}],
        ['a string', { country: 'BR' }, { country: 'BR' }, {}],
        ['a number in a string field as text', { country: 7 }, { country: '7' }, {}],
        ['a number', { age: 30.5 }, { age: '30.5' }, {}],
        ['a number written as text', { age: ' 30 ' }, { age: '30' }, {}],
        ['a word in a number field left over', { age: 'thirty' }, {}, { age: 'thirty' }],
        ['a boolean', { beta: false }, { beta: 'false' }, {}],
        ['a boolean written as text', { beta: 'true' }, { beta: 'true' }, {}],
        ['yes in a boolean field left over', { beta: 'yes' }, {}, { beta: 'yes' }],
        ['an enum value', { plan: 'pro' }, { plan: 'pro' }, {}],
        ['a value outside the enum left over', { plan: 'gold' }, {}, { plan: 'gold' }],
        ['an undeclared key left over', { plan_tier: 'gold' }, {}, { plan_tier: 'gold' }],
        ['an object left over', { country: { code: 'BR' } }, {}, { country: { code: 'BR' } }],
        ['null left over', { age: null }, {}, { age: null }],
    ])('reads %s', (_, attributes, fields, left) => {
        expect(fieldsFromAttributes(schema, attributes)).toStrictEqual({ fields, left });
    });

    it('round-trips what the fields send', () => {
        const fields = { country: 'BR', age: '30', beta: 'true', plan: 'enterprise' };

        expect(fieldsFromAttributes(schema, attributesFromFields(schema, fields))).toStrictEqual({ fields, left: {} });
    });
});
