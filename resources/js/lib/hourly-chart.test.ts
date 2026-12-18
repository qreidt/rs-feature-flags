import { describe, expect, it } from 'vite-plus/test';
import type { HourlyPoint } from '@/types';
import { axisTicks, busiestHour, chartSummary, hourLabel, linePath, scaleTop } from './hourly-chart';

/** 24 hours from 15:00 UTC the day before, with `requests` at the given positions. */
function day(requests: Record<number, number> = {}): HourlyPoint[] {
    const start = Date.parse('2026-12-16T15:00:00Z');

    return Array.from({ length: 24 }, (_, index) => ({
        hour: new Date(start + index * 3_600_000).toISOString(),
        requests: requests[index] ?? 0,
        unchanged: 0,
    }));
}

describe('hourLabel', () => {
    it.each<[string, string, string]>([
        ['2026-12-17T14:00:00Z', 'UTC', '2 PM'],
        ['2026-12-17T14:00:00Z', 'America/Sao_Paulo', '11 AM'],
        ['2026-12-17T00:00:00Z', 'Asia/Tokyo', '9 AM'],
        ['2026-12-17T05:00:00Z', 'America/New_York', '12 AM'],
        ['2026-12-17T14:00:00Z', 'Asia/Kolkata', '7:30 PM'],
    ])('%s in %s reads %s', (iso, timeZone, label) => {
        expect(hourLabel(iso, timeZone)).toBe(label);
    });
});

describe('busiestHour', () => {
    it('is null without a request', () => {
        expect(busiestHour(day())).toBeNull();
    });

    it('is the hour with the most requests, the earliest on a tie', () => {
        const points = day({ 3: 40, 10: 90, 20: 90 });

        expect(busiestHour(points)).toBe(points[10]);
    });
});

describe('chartSummary', () => {
    it('says when nothing came', () => {
        expect(chartSummary(day(), 'UTC')).toBe('No requests in the last 24 hours.');
    });

    it('names the total and the busiest hour in local time', () => {
        expect(chartSummary(day({ 0: 1_000, 23: 2_400 }), 'America/Sao_Paulo')).toBe(
            '3,400 requests in the last 24 hours, the most at 11 AM, with 2,400.',
        );
    });
});

describe('scaleTop', () => {
    it.each<[number, number]>([
        [0, 2],
        [1, 2],
        [3, 4],
        [7, 8],
        [140, 200],
        [12_000, 20_000],
        [9_800, 10_000],
    ])('%i rounds up to %i', (max, top) => {
        expect(scaleTop(max)).toBe(top);
    });
});

describe('axisTicks', () => {
    it('labels the hours that start a quarter of the local day', () => {
        expect(axisTicks(day(), 'UTC')).toEqual([
            { index: 3, label: '6 PM' },
            { index: 9, label: '12 AM' },
            { index: 15, label: '6 AM' },
            { index: 21, label: '12 PM' },
        ]);
        expect(axisTicks(day(), 'America/Sao_Paulo').map((tick) => tick.index)).toEqual([0, 6, 12, 18]);
    });
});

describe('linePath', () => {
    it('centres each value in its slot of a 240 by 100 box, 0 at the bottom', () => {
        expect(linePath([0, 2], 2)).toBe('M60,100 L180,0');
    });
});
