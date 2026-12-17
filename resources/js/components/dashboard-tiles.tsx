import type { ReactNode } from 'react';
import { Card } from '@/components/card';
import { TextLink } from '@/components/catalyst/text';
import { ago, draftsText, readersText } from '@/lib/dashboard';
import type { DashboardTiles as Tiles, EnvironmentSummary } from '@/types';

function Tile({ label, value, children }: { label: string; value: ReactNode; children: ReactNode }) {
    return (
        <Card className="flex flex-col gap-1 py-4">
            <dt className="text-sm/6 font-medium text-zinc-500 dark:text-zinc-400">{label}</dt>
            <dd className="text-2xl/8 font-semibold text-zinc-950 tabular-nums dark:text-white">{value}</dd>
            <dd className="text-sm/5 text-zinc-500 dark:text-zinc-400">{children}</dd>
        </Card>
    );
}

type DashboardTilesProps = {
    environment: EnvironmentSummary;
    totalFlags: number;
    tiles: Tiles;
};

/** Four numbers about the environment shown, above its flags. */
export function DashboardTiles({ environment, totalFlags, tiles }: DashboardTilesProps) {
    const { drafts, last_publish: published, readers } = tiles;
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
            <Tile label="Last publish" value={published?.at ? ago(published.at) : 'None'}>
                {published ? (
                    <>
                        <TextLink href={`/flags/${published.flag}`} className="font-mono">
                            {published.flag}
                        </TextLink>
                        {published.by && `, by ${published.by}`}
                    </>
                ) : (
                    'Not in the last 20 publishes'
                )}
            </Tile>
            <Tile label="Readers" value={readers.connections + readers.keys}>
                {readersText(readers)}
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
