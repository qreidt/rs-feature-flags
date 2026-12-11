import type { Attribute } from '@/types';

/** Test attributes' typed fields: each declared key's text, as its input holds it. */
export type TestFields = Record<string, string>;

const isNumber = (text: string) => text !== '' && Number.isFinite(Number(text));

/** What Evaluate sends: each filled field, typed, in the schema's order. Empty fields are left out. */
export function attributesFromFields(
    schema: Attribute[],
    fields: TestFields,
): Record<string, string | number | boolean> {
    const attributes: Record<string, string | number | boolean> = {};

    for (const { key, data_type } of schema) {
        const text = fields[key]?.trim() ?? '';

        if (text === '') {
            continue;
        }

        if (data_type === 'number') {
            if (isNumber(text)) {
                attributes[key] = Number(text);
            }
        } else if (data_type === 'boolean') {
            if (text === 'true' || text === 'false') {
                attributes[key] = text === 'true';
            }
        } else {
            attributes[key] = text;
        }
    }

    return attributes;
}

/** A value's text in the field of its attribute, or nothing when that field can't show it. */
function fieldText({ data_type, enum_values }: Attribute, value: unknown): string | undefined {
    const text = typeof value === 'string' ? value.trim() : undefined;

    switch (data_type) {
        case 'string':
            return ['string', 'number', 'boolean'].includes(typeof value) ? String(value) : undefined;
        case 'number':
            if (typeof value === 'number') {
                return String(value);
            }

            return text !== undefined && isNumber(text) ? text : undefined;
        case 'boolean':
            if (typeof value === 'boolean') {
                return String(value);
            }

            return text === 'true' || text === 'false' ? text : undefined;
        case 'enum':
            return typeof value === 'string' && enum_values.includes(value) ? value : undefined;
    }
}

/**
 * Fills the fields from a JSON object. Keys the schema lacks, and values their field can't show,
 * are `left` as they were, in order, for the JSON to keep.
 */
export function fieldsFromAttributes(
    schema: Attribute[],
    attributes: Record<string, unknown>,
): { fields: TestFields; left: Record<string, unknown> } {
    const fields: TestFields = {};
    const left: Record<string, unknown> = {};

    for (const [key, value] of Object.entries(attributes)) {
        const attribute = schema.find((declared) => declared.key === key);
        const text = attribute && fieldText(attribute, value);

        if (text === undefined) {
            left[key] = value;
        } else {
            fields[key] = text;
        }
    }

    return { fields, left };
}
