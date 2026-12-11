import { describe, expect, it } from 'vite-plus/test';

import type { GroupKind } from '@/types';

import { groupSize, idsFromText, MAX_IDS } from './saved-groups';

describe('idsFromText', () => {
    it.each<[string, string[]]>([
        ['u_1\nu_2\nu_3', ['u_1', 'u_2', 'u_3']],
        ['u_1, u_2,u_3', ['u_1', 'u_2', 'u_3']],
        [' u_1\nu_2, u_3\r\n\nu_2 ,u_4,,\n u_1 ', ['u_1', 'u_2', 'u_3', 'u_4']],
        [' \n , ', []],
        ['', []],
    ])('reads %j', (text, ids) => {
        expect(idsFromText(text)).toEqual(ids);
    });

    it('keeps the limit the server checks', () => {
        expect(MAX_IDS).toBe(10_000);
    });
});

describe('groupSize', () => {
    it.each<[GroupKind, number, number, string]>([
        ['ids', 1, 0, '1 ID'],
        ['ids', 5, 0, '5 IDs'],
        ['ids', 1204, 0, '1,204 IDs'],
        ['ids', 10_000, 0, '10,000 IDs'],
        ['conditions', 0, 1, '1 condition'],
        ['conditions', 0, 2, '2 conditions'],
    ])('a %s group of %i IDs and %i conditions reads %j', (kind, id_count, condition_count, text) => {
        expect(groupSize({ kind, id_count, condition_count })).toBe(text);
    });
});
