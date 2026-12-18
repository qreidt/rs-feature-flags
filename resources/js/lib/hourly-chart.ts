import type { HourlyPoint } from '@/types';
import { counted } from './dashboard';

const number = new Intl.NumberFormat('en');

/** `undefined` is the browser's own time zone. */
type TimeZone = string | undefined;

function parts(iso: string, timeZone: TimeZone): { hour: number; minute: number } {
    const format = new Intl.DateTimeFormat('en-US', { hour: 'numeric', minute: 'numeric', hourCycle: 'h23', timeZone });
    const found = Object.fromEntries(format.formatToParts(new Date(iso)).map((part) => [part.type, part.value]));

    return { hour: Number(found.hour) % 24, minute: Number(found.minute) };
}

/** An hour's start in local time, as in "2 PM", or "7:30 PM" where the zone is off the hour. */
export function hourLabel(iso: string, timeZone?: string): string {
    const { minute } = parts(iso, timeZone);
    const format = new Intl.DateTimeFormat('en-US', {
        hour: 'numeric',
        minute: minute === 0 ? undefined : '2-digit',
        timeZone,
    });

    return format.format(new Date(iso));
}

/** The hour with the most requests, the earliest on a tie. Null without a request. */
export function busiestHour(points: HourlyPoint[]): HourlyPoint | null {
    return points.reduce<HourlyPoint | null>(
        (busiest, point) => (point.requests > (busiest?.requests ?? 0) ? point : busiest),
        null,
    );
}

/** What the chart shows, in a sentence, for screen readers. */
export function chartSummary(points: HourlyPoint[], timeZone?: string): string {
    const busiest = busiestHour(points);
    if (!busiest) {
        return 'No requests in the last 24 hours.';
    }

    const total = points.reduce((sum, point) => sum + point.requests, 0);

    return `${counted(total, 'request', 'requests')} in the last 24 hours, the most at ${hourLabel(busiest.hour, timeZone)}, with ${number.format(busiest.requests)}.`;
}

/**
 * The top of the y axis: the next of 2, 4, 6, 8 or 10 times a power of ten at or above `max`.
 * Even tops keep the middle gridline's label a whole number.
 */
export function scaleTop(max: number): number {
    if (max <= 2) {
        return 2;
    }

    const power = 10 ** Math.floor(Math.log10(max));
    const step = [2, 4, 6, 8, 10].find((candidate) => candidate * power >= max) ?? 10;

    return step * power;
}

/** The x axis labels, at the hours that start a quarter of the local day. */
export function axisTicks(points: HourlyPoint[], timeZone?: string): { index: number; label: string }[] {
    return points
        .map((point, index) => ({ index, point }))
        .filter(({ point }) => parts(point.hour, timeZone).hour % 6 === 0)
        .map(({ index, point }) => ({ index, label: hourLabel(point.hour, timeZone) }));
}

/** An SVG path through `values` in a 240 by 100 box, each centred in its slot, with `top` at the top. */
export function linePath(values: number[], top: number): string {
    const round = (value: number) => Math.round(value * 10) / 10;

    return values
        .map((value, index) => {
            const x = round(((index + 0.5) / values.length) * 240);
            const y = round(100 - (value / top) * 100);

            return `${index === 0 ? 'M' : 'L'}${x},${y}`;
        })
        .join(' ');
}
