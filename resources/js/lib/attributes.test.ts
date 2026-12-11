import { describe, expect, it } from 'vite-plus/test';

import { describeUse } from './attributes';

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
