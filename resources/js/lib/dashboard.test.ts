import { describe, expect, it } from 'vite-plus/test';
import type { Elsewhere, FlagState } from '@/types';
import { type DashboardFilter, dashboardHref, elsewhereText, stateText } from './dashboard';

describe('dashboardHref', () => {
    it.each<[string, DashboardFilter, string]>([
        ['no filter', { environment: null, differs: null }, '/dashboard'],
        ['an environment', { environment: 'staging', differs: null }, '/dashboard?environment=staging'],
        ['both', { environment: 'staging', differs: '1' }, '/dashboard?environment=staging&differs=1'],
    ])('%s', (_case, filter, href) => {
        expect(dashboardHref(filter)).toBe(href);
    });
});

describe('stateText', () => {
    it.each<[FlagState, string]>([
        [{ kind: 'off' }, 'Off'],
        [{ kind: 'rollout', percent: 25, count: 1 }, '25% rollout'],
        [{ kind: 'rollout', percent: 0, count: 1 }, '0% rollout'],
        [{ kind: 'rollout', percent: 10, count: 2 }, '2 rollouts'],
        [{ kind: 'rules', count: 1 }, '1 rule'],
        [{ kind: 'rules', count: 3 }, '3 rules'],
        [{ kind: 'default' }, 'Default value'],
    ])('%j reads %s', (state, text) => {
        expect(stateText(state)).toBe(text);
    });
});

describe('elsewhereText', () => {
    it.each<[string, Elsewhere[], string]>([
        ['nothing differs', [], 'Same everywhere'],
        ['one environment', [{ reach: { kind: 'on' }, environments: ['staging'] }], 'On in staging'],
        [
            'two environments that read alike',
            [{ reach: { kind: 'off' }, environments: ['development', 'staging'] }],
            'Off in development and staging',
        ],
        [
            'three environments',
            [{ reach: { kind: 'on' }, environments: ['canary', 'development', 'staging'] }],
            'On in canary, development, and staging',
        ],
        [
            'two groups',
            [
                { reach: { kind: 'off' }, environments: ['development'] },
                { reach: { kind: 'percent', percent: 10 }, environments: ['staging'] },
            ],
            'Off in development; 10% in staging',
        ],
    ])('%s', (_case, groups, text) => {
        expect(elsewhereText(groups)).toBe(text);
    });
});
