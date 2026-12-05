import type { ValueType } from '@/types';

// The text a default value input starts from, the inverse of the server's `ValueType::parse`.
export function defaultValueText(type: ValueType, value: unknown): string {
    if (type === 'json') {
        return JSON.stringify(value, null, 2);
    }

    return typeof value === 'string' ? value : JSON.stringify(value);
}
