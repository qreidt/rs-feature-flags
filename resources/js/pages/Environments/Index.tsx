import { LockClosedIcon } from '@heroicons/react/16/solid';
import { Square3Stack3DIcon } from '@heroicons/react/24/outline';
import { Head, usePage } from '@inertiajs/react';
import { Badge } from '@/components/catalyst/badge';
import { Button } from '@/components/catalyst/button';
import { Heading } from '@/components/catalyst/heading';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/catalyst/table';
import { EmptyState } from '@/components/empty-state';
import AppLayout from '@/layouts/app-layout';
import type { Environment } from '@/types';

const date = new Intl.DateTimeFormat('en', { dateStyle: 'medium' });

export default function Index({ environments }: { environments: Environment[] }) {
    const { can } = usePage().props.auth;

    return (
        <>
            <Head title="Environments" />
            <div className="flex flex-wrap items-end justify-between gap-4">
                <Heading>Environments</Heading>
                {can.manage_environments && <Button href="/environments/create">Create environment</Button>}
            </div>
            {environments.length === 0 ? (
                <EmptyState
                    className="mt-8"
                    icon={Square3Stack3DIcon}
                    title="No environments yet"
                    description="Create an environment, like staging or production, to give each flag its own state there."
                    action={can.manage_environments && <Button href="/environments/create">Create environment</Button>}
                />
            ) : (
                <Table className="mt-8">
                    <TableHead>
                        <TableRow>
                            <TableHeader>Key</TableHeader>
                            <TableHeader>Description</TableHeader>
                            <TableHeader>Created</TableHeader>
                        </TableRow>
                    </TableHead>
                    <TableBody>
                        {environments.map((environment) => (
                            <TableRow
                                key={environment.id}
                                href={can.manage_environments ? `/environments/${environment.key}/edit` : undefined}
                                title={environment.key}
                            >
                                <TableCell>
                                    <span className="flex items-center gap-2">
                                        <span className="font-mono font-medium">{environment.key}</span>
                                        {environment.protected && (
                                            <Badge>
                                                <LockClosedIcon className="size-3" />
                                                Protected
                                            </Badge>
                                        )}
                                    </span>
                                </TableCell>
                                <TableCell className="max-w-md truncate text-zinc-500 dark:text-zinc-400">
                                    {environment.description ?? '—'}
                                </TableCell>
                                <TableCell className="text-zinc-500 dark:text-zinc-400">
                                    {date.format(new Date(environment.created_at))}
                                </TableCell>
                            </TableRow>
                        ))}
                    </TableBody>
                </Table>
            )}
        </>
    );
}

Index.layout = AppLayout;
