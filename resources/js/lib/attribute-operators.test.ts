import { describe, expect, it } from 'vite-plus/test';

import type { Attribute, DataType, Operator } from '@/types';

import { operatorsFor } from './attribute-operators';

const attribute = (data_type: DataType, identifier = false): Attribute => ({
    id: 1,
    key: 'key',
    data_type,
    enum_values: data_type === 'enum' ? ['free', 'pro'] : [],
    description: null,
    identifier,
    archived: false,
    created_at: '2026-12-11T10:00:00Z',
    updated_at: '2026-12-11T10:00:00Z',
});

describe('operatorsFor', () => {
    it.each<[DataType, boolean, Operator[]]>([
        ['string', false, ['equals', 'not_equals', 'in', 'not_in', 'contains']],
        [
            'number',
            false,
            [
                'equals',
                'not_equals',
                'in',
                'not_in',
                'greater_than',
                'greater_than_or_equal',
                'less_than',
                'less_than_or_equal',
            ],
        ],
        ['boolean', false, ['equals', 'not_equals']],
        ['enum', false, ['equals', 'not_equals', 'in', 'not_in']],
        ['string', true, ['equals', 'not_equals', 'in', 'not_in', 'contains', 'in_group', 'not_in_group']],
        [
            'number',
            true,
            [
                'equals',
                'not_equals',
                'in',
                'not_in',
                'greater_than',
                'greater_than_or_equal',
                'less_than',
                'less_than_or_equal',
                'in_group',
                'not_in_group',
            ],
        ],
    ])('a %s attribute, identifier %s, offers %j', (type, identifier, operators) => {
        expect(operatorsFor(attribute(type, identifier))).toEqual(operators);
    });
});
