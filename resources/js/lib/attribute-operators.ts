import type { Attribute, DataType, Operator } from '@/types';

/** The value operators each type allows, in the order the form offers them. `DataType::operators` in Rust. */
export const typeOperators: Record<DataType, Operator[]> = {
    string: ['equals', 'not_equals', 'in', 'not_in', 'contains'],
    number: [
        'equals',
        'not_equals',
        'in',
        'not_in',
        'greater_than',
        'greater_than_or_equal',
        'less_than',
        'less_than_or_equal',
    ],
    boolean: ['equals', 'not_equals'],
    enum: ['equals', 'not_equals', 'in', 'not_in'],
};

/**
 * The operators a condition on `attribute` may use: its type's, then the ID group pair for an
 * identifier. The condition group operators read no attribute, so they aren't listed.
 */
export function operatorsFor(attribute: Attribute): Operator[] {
    const groups: Operator[] = attribute.identifier ? ['in_group', 'not_in_group'] : [];

    return [...typeOperators[attribute.data_type], ...groups];
}
