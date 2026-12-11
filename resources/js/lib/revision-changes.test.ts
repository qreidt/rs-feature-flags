import { describe, expect, it } from 'vite-plus/test';

import type { Change, Rollout, RuleState } from '@/types';

import { blockedMessage, changesByEnvironment, defaultValueChange, rolloutText } from './revision-changes';

const rule: RuleState = { origin_id: 12, description: null, conditions: [], value: true, rollout: null };

const changes: Change[] = [
    { kind: 'default_value', from: false, to: true },
    { kind: 'switch', environment_id: 2, from: false, to: true },
    { kind: 'rule_added', environment_id: 3, number: 2, rule },
    { kind: 'rule_removed', environment_id: 2, number: 1, rule },
];

describe('changesByEnvironment', () => {
    it('groups each environment change by its id and leaves the default value out', () => {
        const grouped = changesByEnvironment(changes);

        expect([...grouped.keys()]).toEqual([2, 3]);
        expect(grouped.get(2)?.map((change) => change.kind)).toEqual(['switch', 'rule_removed']);
        expect(grouped.get(3)?.map((change) => change.kind)).toEqual(['rule_added']);
    });

    it('gives nothing for no changes', () => {
        expect(changesByEnvironment([]).size).toBe(0);
    });
});

describe('defaultValueChange', () => {
    it.each<[Change[], unknown]>([
        [changes, true],
        [changes.slice(1), undefined],
    ])('finds the new default value %#', (list, to) => {
        expect(defaultValueChange(list)?.to).toBe(to);
    });
});

describe('rolloutText', () => {
    it.each<[Rollout | null, string]>([
        [null, 'everyone it matches'],
        [{ percentage: 25, hash_attribute: 'id' }, '25% by id'],
        [{ percentage: 0, hash_attribute: 'company_id' }, '0% by company_id'],
    ])('%j reads %j', (rollout, text) => {
        expect(rolloutText(rollout)).toBe(text);
    });
});

describe('blockedMessage', () => {
    it.each<[string[], string]>([
        [['production'], 'An admin has to publish changes to production'],
        [['staging', 'production'], 'An admin has to publish changes to staging and production'],
        [['eu', 'us', 'asia'], 'An admin has to publish changes to eu, us and asia'],
    ])('%j reads %j', (keys, text) => {
        expect(blockedMessage(keys)).toBe(text);
    });
});
