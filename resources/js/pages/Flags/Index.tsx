import { FlagIcon } from '@heroicons/react/24/outline';
import { Head, usePage } from '@inertiajs/react';
import { Badge } from '@/components/catalyst/badge';
import { Button } from '@/components/catalyst/button';
import { Heading } from '@/components/catalyst/heading';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/catalyst/table';
import { EmptyState } from '@/components/empty-state';
import { FlagTypeBadge } from '@/components/flag-type-badge';
import { Paginator } from '@/components/paginator';
import AppLayout from '@/layouts/app-layout';
import { enabledEnvironmentIds } from '@/lib/flag-environments';
import type { Environment, Flag, Paginator as PaginatorData } from '@/types';

const date = new Intl.DateTimeFormat('en', { dateStyle: 'medium' });

function EnvironmentBadges({ flag, environments }: { flag: Flag; environments: Environment[] }) {
    const on = enabledEnvironmentIds(flag);

    return (
        <div className="flex flex-wrap gap-1">
            {environments.map((environment) => {
                const enabled = on.has(environment.id);

                return (
                    <Badge key={environment.id} color={enabled ? 'green' : 'zinc'} className="font-mono">
                        {environment.key}
                        <span className="sr-only">{enabled ? ' on' : ' off'}</span>
                    </Badge>
                );
            })}
        </div>
    );
}

export default function Index({ flags, environments }: { flags: PaginatorData<Flag>; environments: Environment[] }) {
    const { can } = usePage().props.auth;

    return (
        <>
            <Head title="Flags" />
            <div className="flex flex-wrap items-end justify-between gap-4">
                <Heading>Flags</Heading>
                {can.manage_flags && <Button href="/flags/create">Create flag</Button>}
            </div>
            {flags.total === 0 ? (
                <EmptyState
                    className="mt-8"
                    icon={FlagIcon}
                    title="No flags yet"
                    description="Create a flag to turn a feature on or off without a deploy."
                    action={can.manage_flags && <Button href="/flags/create">Create flag</Button>}
                />
            ) : (
                <>
                    <Table className="mt-8">
                        <TableHead>
                            <TableRow>
                                <TableHeader>Key</TableHeader>
                                <TableHeader>Type</TableHeader>
                                {environments.length > 0 && <TableHeader>Environments</TableHeader>}
                                <TableHeader>Default value</TableHeader>
                                <TableHeader>Updated</TableHeader>
                            </TableRow>
                        </TableHead>
                        <TableBody>
                            {flags.data.map((flag) => (
                                <TableRow key={flag.id} href={`/flags/${flag.key}`} title={flag.key}>
                                    <TableCell className="font-mono font-medium">{flag.key}</TableCell>
                                    <TableCell>
                                        <FlagTypeBadge type={flag.value_type} />
                                    </TableCell>
                                    {environments.length > 0 && (
                                        <TableCell>
                                            <EnvironmentBadges flag={flag} environments={environments} />
                                        </TableCell>
                                    )}
                                    <TableCell className="max-w-xs truncate font-mono text-zinc-500 dark:text-zinc-400">
                                        {JSON.stringify(flag.default_value)}
                                    </TableCell>
                                    <TableCell className="text-zinc-500 dark:text-zinc-400">
                                        {date.format(new Date(flag.updated_at))}
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                    <Paginator paginator={flags} className="mt-6" />
                </>
            )}
        </>
    );
}

Index.layout = AppLayout;
