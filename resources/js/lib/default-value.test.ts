import { describe, expect, it } from 'vite-plus/test';

import type { ValueType } from '@/types';

import { defaultValueText } from './default-value';

describe('defaultValueText', () => {
    it.each<[ValueType, unknown, string]>([
        ['boolean', true, 'true'],
        ['boolean', false, 'false'],
        ['string', 'Welcome back!', 'Welcome back!'],
        ['string', '', ''],
        ['string', '"quoted"', '"quoted"'],
        ['number', 25, '25'],
        ['number', -1.5, '-1.5'],
        ['json', { plans: ['free'] }, '{\n  "plans": [\n    "free"\n  ]\n}'],
        ['json', null, 'null'],
    ])('%s %j is %j', (type, value, text) => {
        expect(defaultValueText(type, value)).toBe(text);
    });
});
