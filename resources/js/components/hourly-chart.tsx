import clsx from 'clsx';
import { type FocusEvent, type KeyboardEvent, type PointerEvent, useId, useState, useSyncExternalStore } from 'react';
import { Card } from '@/components/card';
import { Subheading } from '@/components/catalyst/heading';
import { Text } from '@/components/catalyst/text';
import { compact, counted } from '@/lib/dashboard';
import { axisTicks, chartSummary, hourLabel, linePath, scaleTop } from '@/lib/hourly-chart';
import type { HourlyPoint } from '@/types';

const number = new Intl.NumberFormat('en');

const unchanging = () => () => {};

/**
 * The browser's time zone. A server render can't know it, so hydration renders UTC first and
 * React swaps in the local labels right after, instead of tripping over a mismatch.
 */
function useTimeZone(): string {
    return useSyncExternalStore(
        unchanging,
        () => Intl.DateTimeFormat().resolvedOptions().timeZone,
        () => 'UTC',
    );
}

/** The left edge of an hour's slot's centre, as a share of the plot's width. */
function left(index: number, count: number): string {
    return `${((index + 0.5) / count) * 100}%`;
}

type HourlyChartProps = {
    environment: string;
    /** Oldest first. */
    points: HourlyPoint[];
};

/** The environment's requests per hour over the last 24, in the browser's time zone. */
export function HourlyChart({ environment, points }: HourlyChartProps) {
    const [active, setActive] = useState<number | null>(null);
    const [fromKeyboard, setFromKeyboard] = useState(false);
    const summary = useId();
    const timeZone = useTimeZone();
    const top = scaleTop(Math.max(0, ...points.map((point) => point.requests)));
    const last = points.length - 1;
    const point = active === null ? null : points[active];

    const follow = (event: PointerEvent<HTMLDivElement>) => {
        const box = event.currentTarget.getBoundingClientRect();
        const index = Math.floor(((event.clientX - box.left) / box.width) * points.length);
        setFromKeyboard(false);
        setActive(Math.min(last, Math.max(0, index)));
    };

    // A finger leaves the plot as it lifts, so only a mouse or pen leaving hides the hour.
    const leave = (event: PointerEvent<HTMLDivElement>) => {
        if (event.pointerType !== 'touch') {
            setActive(null);
        }
    };

    // A tap focuses the plot too, and that hour is the one tapped.
    const focus = (event: FocusEvent<HTMLDivElement>) => {
        if (event.currentTarget.matches(':focus-visible')) {
            setFromKeyboard(true);
            setActive((current) => current ?? last);
        }
    };

    const step = (event: KeyboardEvent<HTMLDivElement>) => {
        if (event.key === 'Escape') {
            setActive(null);
            return;
        }

        const from = active ?? last;
        const moves: Record<string, number> = { ArrowLeft: from - 1, ArrowRight: from + 1, Home: 0, End: last };
        if (!(event.key in moves)) {
            return;
        }

        event.preventDefault();
        setFromKeyboard(true);
        setActive(Math.min(last, Math.max(0, moves[event.key])));
    };

    return (
        <Card className="py-5">
            <Subheading>Requests per hour</Subheading>
            <Text>
                Last 24 hours in <span className="font-mono">{environment}</span>, in your time zone.
            </Text>
            <p id={summary} className="sr-only">
                {chartSummary(points, timeZone)}
            </p>
            <div className="mt-6 flex gap-2">
                <div
                    aria-hidden="true"
                    className="relative h-35 w-9 shrink-0 text-right text-xs/3 text-zinc-500 tabular-nums dark:text-zinc-400"
                >
                    <span className="absolute -top-1.5 right-0">{compact(top)}</span>
                    <span className="absolute top-1/2 right-0 -translate-y-1/2">{compact(top / 2)}</span>
                    <span className="absolute right-0 -bottom-1.5">0</span>
                </div>
                <div className="min-w-0 flex-1">
                    <div
                        role="group"
                        tabIndex={0}
                        aria-label="Requests per hour. Use the arrow keys to move between hours."
                        aria-describedby={summary}
                        onPointerDown={follow}
                        onPointerMove={follow}
                        onPointerLeave={leave}
                        onKeyDown={step}
                        onFocus={focus}
                        onBlur={() => setActive(null)}
                        className="relative h-35 touch-pan-y rounded-sm outline-offset-4 focus-visible:outline-2 focus-visible:outline-blue-500"
                    >
                        <div className="absolute inset-x-0 top-0 border-t border-zinc-950/5 dark:border-white/5" />
                        <div className="absolute inset-x-0 top-1/2 border-t border-zinc-950/5 dark:border-white/5" />
                        <div className="absolute inset-x-0 bottom-0 border-t border-zinc-950/15 dark:border-white/15" />
                        {point && active !== null && (
                            <div
                                className="absolute inset-y-0 border-l border-zinc-950/20 dark:border-white/20"
                                style={{ left: left(active, points.length) }}
                            />
                        )}
                        <svg
                            aria-hidden="true"
                            viewBox="0 0 240 100"
                            preserveAspectRatio="none"
                            className="absolute inset-0 size-full overflow-visible"
                        >
                            <path
                                d={linePath(
                                    points.map((hour) => hour.requests),
                                    top,
                                )}
                                fill="none"
                                strokeWidth={2}
                                strokeLinejoin="round"
                                strokeLinecap="round"
                                vectorEffect="non-scaling-stroke"
                                className="stroke-blue-600 dark:stroke-blue-500"
                            />
                        </svg>
                        {point && active !== null && (
                            <>
                                <div
                                    aria-hidden="true"
                                    className="absolute size-2.5 -translate-x-1/2 -translate-y-1/2 rounded-full bg-blue-600 ring-2 ring-white dark:bg-blue-500 dark:ring-zinc-900"
                                    style={{
                                        left: left(active, points.length),
                                        top: `${100 - (point.requests / top) * 100}%`,
                                    }}
                                />
                                <div
                                    aria-hidden="true"
                                    className={clsx(
                                        'pointer-events-none absolute -top-2 z-10 flex -translate-y-full flex-col rounded-lg bg-white px-2.5 py-1.5 text-sm/5 whitespace-nowrap shadow-lg ring-1 ring-zinc-950/10 dark:bg-zinc-800 dark:ring-white/10',
                                        active < 4
                                            ? 'translate-x-0'
                                            : active > last - 4
                                              ? '-translate-x-full'
                                              : '-translate-x-1/2',
                                    )}
                                    style={{ left: left(active, points.length) }}
                                >
                                    <span className="text-zinc-500 dark:text-zinc-400">
                                        {hourLabel(point.hour, timeZone)}
                                    </span>
                                    <span className="flex items-center gap-2 text-zinc-950 dark:text-white">
                                        <span className="h-0.75 w-2.5 rounded-full bg-blue-600 dark:bg-blue-500" />
                                        <span className="font-semibold tabular-nums">
                                            {number.format(point.requests)}
                                        </span>
                                        <span className="text-zinc-500 dark:text-zinc-400">
                                            {point.requests === 1 ? 'request' : 'requests'}
                                        </span>
                                    </span>
                                    {point.unchanged > 0 && (
                                        <span className="text-zinc-500 tabular-nums dark:text-zinc-400">
                                            {number.format(point.unchanged)} unchanged (304)
                                        </span>
                                    )}
                                </div>
                            </>
                        )}
                    </div>
                    <div aria-hidden="true" className="relative mt-2 h-4 text-xs/4 text-zinc-500 dark:text-zinc-400">
                        {axisTicks(points, timeZone).map((tick) => (
                            <span
                                key={tick.index}
                                className="absolute -translate-x-1/2 whitespace-nowrap"
                                style={{ left: left(tick.index, points.length) }}
                            >
                                {tick.label}
                            </span>
                        ))}
                    </div>
                </div>
            </div>
            <p aria-live="polite" className="sr-only">
                {fromKeyboard && point
                    ? `${hourLabel(point.hour, timeZone)}, ${counted(point.requests, 'request', 'requests')}`
                    : ''}
            </p>
            {/* A table won't shrink to sr-only's 1px, so the wrapper hides it without widening the page. */}
            <div className="sr-only">
                <table>
                    <caption>Requests per hour in {environment}, in your time zone</caption>
                    <thead>
                        <tr>
                            <th scope="col">Hour</th>
                            <th scope="col">Requests</th>
                            <th scope="col">Answered unchanged (304)</th>
                        </tr>
                    </thead>
                    <tbody>
                        {points.map((hour) => (
                            <tr key={hour.hour}>
                                <th scope="row">{hourLabel(hour.hour, timeZone)}</th>
                                <td>{number.format(hour.requests)}</td>
                                <td>{number.format(hour.unchanged)}</td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
        </Card>
    );
}
