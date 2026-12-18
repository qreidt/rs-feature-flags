import { usePage } from '@inertiajs/react';
import clsx from 'clsx';
import { Card } from '@/components/card';
import { Link } from '@/components/catalyst/link';
import { Subheading } from '@/components/catalyst/heading';
import { Text, TextLink } from '@/components/catalyst/text';
import { ProjectBadge } from '@/components/project-badge';
import { ago, counted, silent } from '@/lib/dashboard';
import type { Reader } from '@/types';

/** Keys have no page of their own, so a key opens the list it's in. */
function readerHref(reader: Reader): string {
    return reader.kind === 'sdk_connection' ? `/sdk-connections/${reader.id}` : '/api-keys';
}

/** The SDK connections and API keys that read the environment shown. */
export function ReadersCard({ environment, readers }: { environment: string; readers: Reader[] }) {
    const { can } = usePage().props.auth;

    return (
        <Card className="py-5">
            <Subheading>Who reads it</Subheading>
            <Text>
                The apps and backends that read <span className="font-mono">{environment}</span>, with their requests in
                the last 24 hours.
            </Text>
            {readers.length === 0 ? (
                <Text className="mt-4">
                    No SDK connection or API key reads it yet.
                    {can.manage_sdk_connections && (
                        <>
                            {' '}
                            <TextLink href="/sdk-connections/create">Create an SDK connection</TextLink>.
                        </>
                    )}
                </Text>
            ) : (
                <ul className="mt-3 divide-y divide-zinc-950/5 dark:divide-white/5">
                    {readers.map((reader) => (
                        <li key={`${reader.kind}-${reader.id}`} className="flex items-start justify-between gap-4 py-3">
                            <div className="min-w-0">
                                <Link
                                    href={readerHref(reader)}
                                    className="text-sm/6 font-medium text-zinc-950 hover:underline dark:text-white"
                                >
                                    {reader.name}
                                </Link>
                                <div className="mt-1 flex flex-wrap items-center gap-2 text-sm/5 text-zinc-500 dark:text-zinc-400">
                                    {reader.kind === 'sdk_connection' ? (
                                        'SDK connection'
                                    ) : (
                                        <>
                                            API key <span className="font-mono">{reader.prefix}…</span>
                                        </>
                                    )}
                                    {reader.project && <ProjectBadge project={reader.project} />}
                                </div>
                            </div>
                            <div className="flex shrink-0 flex-col items-end">
                                <span className="text-sm/6 text-zinc-950 tabular-nums dark:text-white">
                                    {counted(reader.requests_24h, 'request', 'requests')}
                                </span>
                                <span
                                    className={clsx(
                                        'inline-flex items-center gap-1.5 text-sm/5',
                                        silent(reader.last_used_at)
                                            ? 'font-medium text-amber-700 dark:text-amber-400'
                                            : 'text-zinc-500 dark:text-zinc-400',
                                    )}
                                >
                                    {silent(reader.last_used_at) && (
                                        <span aria-hidden="true" className="size-1.5 rounded-full bg-amber-500" />
                                    )}
                                    {reader.last_used_at ? (
                                        <span>
                                            <span className="sr-only">Last request </span>
                                            {ago(reader.last_used_at)}
                                        </span>
                                    ) : (
                                        'Never used'
                                    )}
                                </span>
                            </div>
                        </li>
                    ))}
                </ul>
            )}
        </Card>
    );
}
