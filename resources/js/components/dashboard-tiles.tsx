import type { ReactNode } from 'react';
import { Card } from '@/components/card';
import { TextLink } from '@/components/catalyst/text';
import { compact, draftsText, trafficText } from '@/lib/dashboard';
import { linePath, scaleTop } from '@/lib/hourly-chart';
import type { EnvironmentSummary, HourlyPoint, DashboardTiles as Tiles } from '@/types';

function Tile({ label, value, children }: { label: string; value: ReactNode; children: ReactNode }) {
    return (
        <Card className="flex flex-col gap-1 py-4">
            <dt className="text-sm/6 font-medium text-zinc-500 dark:text-zinc-400">{label}</dt>
            <dd className="text-2xl/8 font-semibold text-zinc-950 tabular-nums dark:text-white">{value}</dd>
            <dd className="text-sm/5 text-zinc-500 dark:text-zinc-400">{children}</dd>
        </Card>
    );
}

/** The hourly line in small, beside the count it adds up to. The chart below has the detail. */
function Sparkline({ points }: { points: HourlyPoint[] }) {
    const values = points.map((point) => point.requests);

    return (
        <svg
            aria-hidden="true"
            viewBox="0 0 240 100"
            preserveAspectRatio="none"
            className="mb-1.5 h-8 w-24 shrink-0 overflow-visible"
        >
            <path
                d={linePath(values, scaleTop(Math.max(0, ...values)))}
                fill="none"
                strokeWidth={2}
                strokeLinejoin="round"
                strokeLinecap="round"
                vectorEffect="non-scaling-stroke"
                className="stroke-blue-600 dark:stroke-blue-500"
            />
        </svg>
    );
}

type DashboardTilesProps = {
    environment: EnvironmentSummary;
    totalFlags: number;
    tiles: Tiles;
    hourly: HourlyPoint[];
    /** The newest request any reader made, null before the first. */
    lastRequest: string | null;
};

/** Four numbers about the environment shown, above its flags. */
export function DashboardTiles({ environment, totalFlags, tiles, hourly, lastRequest }: DashboardTilesProps) {
    const { drafts, streams_open: streams } = tiles;
    const share = totalFlags === 0 ? 0 : Math.round((environment.flags_on / totalFlags) * 100);

    return (
        <dl className="mt-6 grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4">
            <Tile
                label="Flags on"
                value={
                    <>
                        {environment.flags_on}{' '}
                        <span className="text-base font-medium text-zinc-500 dark:text-zinc-400">of {totalFlags}</span>
                    </>
                }
            >
                <span
                    role="img"
                    aria-label={`${environment.flags_on} of ${totalFlags} flags are on in ${environment.key}`}
                    className="mt-1 mb-2 block h-1.5 overflow-hidden rounded-full bg-green-600/15 dark:bg-green-500/15"
                >
                    <span
                        className="block h-full rounded-full bg-green-600 dark:bg-green-500"
                        style={{ width: `${share}%` }}
                    />
                </span>
                {environment.partial === 0
                    ? 'None in a partial rollout'
                    : `${environment.partial} in a partial rollout`}
            </Tile>
            <Tile
                label="Requests, 24 hours"
                value={
                    <span className="flex items-end justify-between gap-3">
                        {compact(environment.requests_24h)}
                        <Sparkline points={hourly} />
                    </span>
                }
            >
                {trafficText(hourly, lastRequest)}
            </Tile>
            <Tile label="Streams open now" value={streams}>
                {streams === 0 ? 'No SDK is listening for changes' : 'SDKs listening for changes'}
            </Tile>
            <Tile label="Open drafts" value={drafts.count}>
                {draftsText(drafts.count, drafts.first)}
                {drafts.count > 0 && (
                    <span className="block">
                        {environment.protected && 'Only an admin publishes them here. '}
                        <TextLink href="/flags?status=draft">Review drafts</TextLink>
                    </span>
                )}
            </Tile>
        </dl>
    );
}
