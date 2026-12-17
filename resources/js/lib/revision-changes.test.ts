import { describe, expect, it } from 'vite-plus/test';

import type { Change, Condition, GroupSummary, Rollout, RuleState } from '@/types';

import {
    blockedMessage,
    changesByEnvironment,
    defaultValueChange,
    describeRule,
    keyList,
    reachText,
    rolloutNote,
    rolloutText,
} from './revision-changes';
import type { SentencePart } from './targeting-rules';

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

const country: Condition = { attribute: 'country', operator: 'in', values: ['BR', 'PT'] };
const plan: Condition = { attribute: 'plan', operator: 'equals', values: ['pro'] };

/** The sentence, with each changed part in square brackets. */
const read = (parts: SentencePart[]) => parts.map(({ text, changed }) => (changed ? `[${text}]` : text)).join('');

/** Was and Now, as an edited rule shows them. */
const edit = (from: Partial<RuleState>, to: Partial<RuleState>, groups: GroupSummary[] = []) => {
    const [was, now] = [
        { ...rule, ...from },
        { ...rule, ...to },
    ];

    return [read(describeRule(was, groups, { against: now })), read(describeRule(now, groups, { against: was }))];
};

describe('describeRule', () => {
    it.each<[Partial<RuleState>, string]>([
        [{}, 'Everyone gets true'],
        [{ rollout: { percentage: 25, hash_attribute: 'id' } }, '25% of users by id get true'],
        [{ conditions: [country, plan] }, 'If country is one of BR, PT and plan is pro, serve true'],
        [
            { conditions: [plan], value: { max: 5 }, rollout: { percentage: 5, hash_attribute: 'account_id' } },
            'If plan is pro, serve {"max":5} to 5% of users by account_id',
        ],
    ])('reads %j', (state, sentence) => {
        expect(read(describeRule({ ...rule, ...state }, []))).toBe(sentence);
    });

    it('flags only the values that came or went, and puts them first', () => {
        expect(
            edit({ conditions: [country, plan] }, { conditions: [{ ...country, values: ['BR', 'AR', 'CL'] }, plan] }),
        ).toEqual([
            'If country is one of [PT], BR and plan is pro, serve true',
            'If country is one of [AR], [CL], BR and plan is pro, serve true',
        ]);
    });

    it('cuts the unchanged values of a long list, never a changed one', () => {
        const ids = Array.from({ length: 60 }, (_, index) => `u${index}`);
        const added = ['n1', 'n2', 'n3', 'n4', 'n5', 'n6'];

        expect(
            edit(
                { conditions: [{ attribute: 'id', operator: 'in', values: ids }] },
                { conditions: [{ attribute: 'id', operator: 'in', values: [...ids, ...added] }] },
            ),
        ).toEqual([
            'If id is one of u0, u1, u2, u3 and 56 more, serve true',
            'If id is one of [n1], [n2], [n3], [n4], [n5], [n6], u0, u1, u2, u3 and 56 more, serve true',
        ]);
    });

    it('cuts a list to a limit when nothing is compared', () => {
        const long = { ...rule, conditions: [{ ...country, values: ['AR', 'BR', 'CL', 'PT', 'UY'] }] };

        expect(read(describeRule(long, []))).toBe('If country is one of AR, BR, CL, PT, UY, serve true');
        expect(read(describeRule(long, [], { limit: 4 }))).toBe(
            'If country is one of AR, BR, CL, PT and 1 more, serve true',
        );
    });

    it.each<[string, Partial<RuleState>, Partial<RuleState>, string[]]>([
        [
            'an operator',
            { conditions: [plan] },
            { conditions: [{ ...plan, operator: 'not_equals' }] },
            ['If plan [is] pro, serve true', 'If plan [is not] pro, serve true'],
        ],
        [
            'an added condition',
            { conditions: [country] },
            { conditions: [plan, country] },
            [
                'If country is one of BR, PT, serve true',
                'If [plan] [is] [pro] and country is one of BR, PT, serve true',
            ],
        ],
        [
            'the last condition going',
            { conditions: [plan] },
            {},
            ['If [plan] [is] [pro], serve true', '[Everyone] gets true'],
        ],
        [
            'the value',
            { value: { max: 5 } },
            { value: { max: 6 } },
            ['Everyone gets [{"max":5}]', 'Everyone gets [{"max":6}]'],
        ],
        [
            'a percentage',
            { conditions: [plan], rollout: { percentage: 10, hash_attribute: 'id' } },
            { conditions: [plan], rollout: { percentage: 25, hash_attribute: 'id' } },
            [
                'If plan is pro, serve true to [10%] of users by id',
                'If plan is pro, serve true to [25%] of users by id',
            ],
        ],
        [
            'a first rollout',
            { conditions: [plan] },
            { conditions: [plan], rollout: { percentage: 25, hash_attribute: 'id' } },
            ['If plan is pro, serve true', 'If plan is pro, serve true to [25%] of users by [id]'],
        ],
    ])('flags %s', (_, from, to, sentences) => {
        expect(edit(from, to)).toEqual(sentences);
    });

    it('pairs two conditions on one attribute in order', () => {
        const age = (operator: Condition['operator'], value: string): Condition => ({
            attribute: 'age',
            operator,
            values: [value],
        });

        expect(
            edit(
                { conditions: [age('greater_than', '18'), age('less_than', '65')] },
                { conditions: [age('less_than', '70'), age('greater_than', '18')] },
            ),
        ).toEqual([
            'If age is greater than 18 and age is less than [65], serve true',
            'If age is less than [70] and age is greater than 18, serve true',
        ]);
    });

    it('names groups, and flags a group that takes the place of another or of a value', () => {
        const group = (key: string, name: string): GroupSummary => ({
            id: 1,
            key,
            name,
            description: null,
            kind: 'ids',
            attribute: 'id',
            id_count: 5,
            condition_count: 0,
        });
        const inGroup = (key: string): Condition => ({ attribute: 'id', operator: 'in_group', values: [key] });
        const groups = [group('beta', 'Beta testers'), group('staff', 'Staff')];

        expect(edit({ conditions: [inGroup('beta')] }, { conditions: [inGroup('staff')] }, groups)).toEqual([
            'If id is in group [Beta testers] (5 IDs), serve true',
            'If id is in group [Staff] (5 IDs), serve true',
        ]);
        expect(
            edit(
                { conditions: [{ attribute: 'id', operator: 'equals', values: ['beta'] }] },
                { conditions: [inGroup('beta')] },
                groups,
            ),
        ).toEqual(['If id [is] [beta], serve true', 'If id [is in group] [Beta testers] (5 IDs), serve true']);
    });
});

describe('rolloutText', () => {
    it.each<[Rollout | null, string]>([
        [null, 'everyone it matches'],
        [{ percentage: 25, hash_attribute: 'id' }, '25% of users by id'],
        [{ percentage: 0, hash_attribute: 'company_id' }, '0% of users by company_id'],
    ])('%j reads %j', (rollout, text) => {
        expect(rolloutText(rollout)).toBe(text);
    });
});

describe('rolloutNote', () => {
    const by = (hash_attribute: string, percentage: number): Rollout => ({ percentage, hash_attribute });
    const stays = 'Everyone already in the rollout stays in it.';
    const leaves = 'Some users who get this value now will lose it.';

    it.each<[Rollout | null, Rollout | null, string]>([
        [by('id', 10), by('id', 25), stays],
        [by('id', 25), by('id', 10), leaves],
        [by('id', 10), null, stays],
        [null, by('id', 50), leaves],
        [
            by('id', 10),
            by('account_id', 25),
            'Splitting by account_id picks other users, so some who get this value now can lose it.',
        ],
    ])('from %j to %j says who stays', (from, to, note) => {
        expect(rolloutNote(from, to)).toBe(note);
    });
});

describe('keyList', () => {
    it.each<[string[], string]>([
        [[], ''],
        [['production'], 'production'],
        [['staging', 'production'], 'staging and production'],
        [['eu', 'us', 'asia'], 'eu, us and asia'],
    ])('%j reads %j', (keys, text) => {
        expect(keyList(keys)).toBe(text);
    });
});

describe('reachText', () => {
    it.each<[string[], string]>([
        [['production'], 'Publishing reaches production.'],
        [['staging', 'production'], 'Publishing reaches staging and production.'],
        [[], 'Publishing reaches no environment yet, as the flag is off in all of them.'],
    ])('%j reads %j', (keys, text) => {
        expect(reachText(keys)).toBe(text);
    });
});

describe('blockedMessage', () => {
    it('names the protected environments', () => {
        expect(blockedMessage(['staging', 'production'])).toBe(
            'An admin has to publish changes to staging and production',
        );
    });
});
