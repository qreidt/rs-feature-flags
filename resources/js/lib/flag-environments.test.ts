import { describe, expect, it } from 'vite-plus/test';

import type { Flag, FlagEnvironment } from '@/types';

import { enabledEnvironmentIds } from './flag-environments';

const row = (environment_id: number, enabled: boolean): FlagEnvironment => ({
    id: environment_id,
    flag_id: 1,
    flag_revision_id: 1,
    environment_id,
    enabled,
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

describe('enabledEnvironmentIds', () => {
    it.each<[string, FlagEnvironment[] | undefined, number[]]>([
        ['rows not loaded', undefined, []],
        ['no rows', [], []],
        ['one on row', [row(1, true)], [1]],
        ['an off row', [row(2, false)], []],
        ['on and off rows', [row(1, true), row(2, false), row(3, true)], [1, 3]],
    ])('%s gives %j', (_case, rows, ids) => {
        expect([...enabledEnvironmentIds(flag(rows))]).toEqual(ids);
    });
});
