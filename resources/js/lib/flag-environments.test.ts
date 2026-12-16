import { describe, expect, it } from 'vite-plus/test';

import type { Flag, FlagEnvironment } from '@/types';

import { activeRules } from './flag-environments';

const row = (environment_id: number, enabled: boolean, targeting_rules_count?: number): FlagEnvironment => ({
    id: environment_id,
    flag_id: 1,
    flag_revision_id: 1,
    environment_id,
    enabled,
    targeting_rules_count,
    created_at: '2026-12-05T00:00:00Z',
    updated_at: '2026-12-05T00:00:00Z',
});

const flag = (flag_environments?: FlagEnvironment[]): Flag => ({
    id: 1,
    key: 'checkout-redesign',
    value_type: 'boolean',
    description: null,
    default_value: false,
    project_id: null,
    published_revision_id: 1,
    created_at: '2026-12-05T00:00:00Z',
    updated_at: '2026-12-05T00:00:00Z',
    published_revision: {
        id: 1,
        flag_id: 1,
        number: 1,
        status: 'published',
        default_value: false,
        comment: null,
        created_by: null,
        published_by: null,
        published_at: '2026-12-05T00:00:00Z',
        created_at: '2026-12-05T00:00:00Z',
        updated_at: '2026-12-05T00:00:00Z',
        flag_environments,
    },
});

describe('activeRules', () => {
    it.each<[string, FlagEnvironment[] | undefined, number]>([
        ['rows not loaded', undefined, 0],
        ['no rows', [], 0],
        ['rules where it is on', [row(1, true, 3)], 3],
        ['rules where it is off', [row(2, false, 2)], 0],
        ['a mix', [row(1, true, 3), row(2, false, 2), row(3, true, 1)], 4],
        ['no count loaded', [row(1, true)], 0],
    ])('%s gives %j', (_case, rows, count) => {
        expect(activeRules(flag(rows))).toBe(count);
    });
});
