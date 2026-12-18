import { describe, expect, it } from 'vite-plus/test';
import type { DraftSummary, Elsewhere, FlagState, HourlyPoint, WebhookStatus } from '@/types';
import {
    compact,
    healthLabel,
    silent,
    trafficText,
    ago,
    type DashboardFilter,
    dashboardHref,
    draftsText,
    elsewhereText,
    stateText,
    webhookLabel,
    webhookRetryText,
    webhookSentText,
} from './dashboard';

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

describe('ago', () => {
    const now = new Date('2026-12-17T15:00:00Z');

    it.each<[string, string]>([
        ['2026-12-17T14:59:30Z', 'just now'],
        ['2026-12-17T14:59:00Z', '1 minute ago'],
        ['2026-12-17T14:12:00Z', '48 minutes ago'],
        ['2026-12-17T12:00:00Z', '3 hours ago'],
        ['2026-12-16T12:00:00Z', 'yesterday'],
        ['2026-12-05T15:00:00Z', '12 days ago'],
        ['2026-10-03T12:00:00Z', 'Oct 3, 2026'],
        // A clock a little ahead of the server's still reads as now...
        ['2026-12-17T15:00:20Z', 'just now'],
    ])('%s reads %s', (iso, text) => {
        expect(ago(iso, now)).toBe(text);
    });
});

describe('draftsText', () => {
    const draft = (flag: string, by: string | null = 'Ana Souza'): DraftSummary => ({
        flag,
        by,
        opened_at: '2026-12-17T12:00:00Z',
    });

    it.each<[string, number, DraftSummary[], string]>([
        ['none', 0, [], 'No open draft changes it'],
        ['one', 1, [draft('banner')], 'banner, by Ana Souza'],
        ['one by a removed user', 1, [draft('banner', null)], 'banner'],
        ['two', 2, [draft('banner'), draft('limit')], 'banner and limit'],
        ['four', 4, [draft('banner'), draft('limit')], 'banner, limit and 2 more'],
    ])('%s', (_case, count, first, text) => {
        expect(draftsText(count, first)).toBe(text);
    });
});

describe('webhookLabel', () => {
    it.each<[WebhookStatus, string]>([
        [{ kind: 'healthy' }, 'Healthy'],
        [{ kind: 'failing', next_retry_at: '2026-12-17T15:04:00Z' }, 'Failing'],
        [{ kind: 'gave_up', attempts: 5 }, 'Gave up'],
        [{ kind: 'disabled' }, 'Disabled'],
        [{ kind: 'no_deliveries' }, 'No deliveries yet'],
    ])('%j reads %s', (status, text) => {
        expect(webhookLabel(status)).toBe(text);
    });
});

describe('webhookRetryText', () => {
    const now = new Date('2026-12-17T15:00:00Z');

    it.each<[WebhookStatus, string | null]>([
        [{ kind: 'failing', next_retry_at: '2026-12-17T15:04:10Z' }, 'Next retry in 4 minutes'],
        [{ kind: 'failing', next_retry_at: '2026-12-17T17:00:00Z' }, 'Next retry in 2 hours'],
        // A worker that's behind leaves the retry overdue...
        [{ kind: 'failing', next_retry_at: '2026-12-17T14:58:00Z' }, 'Retrying now'],
        [{ kind: 'gave_up', attempts: 5 }, 'Gave up after 5 attempts'],
        [{ kind: 'healthy' }, null],
    ])('%j reads %s', (status, text) => {
        expect(webhookRetryText(status, now)).toBe(text);
    });
});

describe('webhookSentText', () => {
    it.each<[number, number, string]>([
        [0, 0, 'Nothing sent in 24 hours'],
        [1, 1, '1 of 1 event delivered in 24 hours'],
        [4, 3, '3 of 4 events delivered in 24 hours'],
    ])('%i sent, %i delivered', (sent, delivered, text) => {
        expect(webhookSentText(sent, delivered)).toBe(text);
    });
});

describe('compact', () => {
    it.each<[number, string]>([
        [0, '0'],
        [940, '940'],
        [14_310, '14.3K'],
        [193_352, '193K'],
        [2_400_000, '2.4M'],
    ])('%i reads %s', (count, text) => {
        expect(compact(count)).toBe(text);
    });
});

describe('healthLabel', () => {
    it.each([
        ['failing', 'Failing'],
        ['no_readers', 'No readers'],
        ['quiet', 'Quiet'],
        ['healthy', 'Healthy'],
    ] as const)('%s reads %s', (health, label) => {
        expect(healthLabel(health)).toBe(label);
    });
});

describe('silent', () => {
    const now = new Date('2026-12-17T14:25:00Z');

    it.each<[string | null, boolean]>([
        [null, true],
        ['2026-12-17T14:20:00Z', false],
        ['2026-12-10T14:26:00Z', false],
        ['2026-12-10T14:25:00Z', true],
        ['2026-11-02T09:00:00Z', true],
    ])('a reader last used at %s is silent: %s', (lastUsedAt, expected) => {
        expect(silent(lastUsedAt, now)).toBe(expected);
    });
});

describe('trafficText', () => {
    const now = new Date('2026-12-17T14:25:00Z');
    const hour = (requests: number, unchanged: number): HourlyPoint => ({
        hour: '2026-12-17T14:00:00Z',
        requests,
        unchanged,
    });

    it('gives the share answered 304', () => {
        expect(trafficText([hour(30, 24), hour(10, 10)], null, now)).toBe('85% answered unchanged (304)');
    });

    it('says when the last request came, without one in 24 hours', () => {
        expect(trafficText([hour(0, 0)], '2026-12-08T10:00:00Z', now)).toBe('Last request 9 days ago');
    });

    it('says when there never was one', () => {
        expect(trafficText([hour(0, 0)], null, now)).toBe('No request yet');
    });
});
