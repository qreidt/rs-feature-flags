import { FlagIcon } from '@heroicons/react/24/outline';
import { Head } from '@inertiajs/react';
import { Button } from '@/components/catalyst/button';
import { Heading } from '@/components/catalyst/heading';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/catalyst/table';
import { EmptyState } from '@/components/empty-state';
import { FlagTypeBadge } from '@/components/flag-type-badge';
import { Paginator } from '@/components/paginator';
import AppLayout from '@/layouts/app-layout';
import type { Flag, Paginator as PaginatorData } from '@/types';

const date = new Intl.DateTimeFormat('en', { dateStyle: 'medium' });

export default function Index({ flags }: { flags: PaginatorData<Flag> }) {
    return (
        <>
            <Head title="Flags" />
            <div className="flex flex-wrap items-end justify-between gap-4">
                <Heading>Flags</Heading>
                <Button href="/flags/create">Create flag</Button>
            </div>
            {flags.total === 0 ? (
                <EmptyState
                    className="mt-8"
                    icon={FlagIcon}
                    title="No flags yet"
                    description="Create a flag to turn a feature on or off without a deploy."
                    action={<Button href="/flags/create">Create flag</Button>}
                />
            ) : (
                <>
                    <Table className="mt-8">
                        <TableHead>
                            <TableRow>
                                <TableHeader>Key</TableHeader>
                                <TableHeader>Type</TableHeader>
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
