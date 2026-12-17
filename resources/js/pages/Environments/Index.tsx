import { LockClosedIcon, PlusIcon } from '@heroicons/react/16/solid';
import { Square3Stack3DIcon } from '@heroicons/react/24/outline';
import { Head, usePage } from '@inertiajs/react';
import { Badge } from '@/components/catalyst/badge';
import { Button } from '@/components/catalyst/button';
import { TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/catalyst/table';
import { TableCard } from '@/components/card';
import { EmptyState } from '@/components/empty-state';
import { PageHeader } from '@/components/page-header';
import AppLayout from '@/layouts/app-layout';
import type { Environment } from '@/types';

const date = new Intl.DateTimeFormat('en', { dateStyle: 'medium' });

export default function Index({ environments }: { environments: Environment[] }) {
    const { can } = usePage().props.auth;
    const create = can.manage_environments && (
        <Button href="/environments/create">
            <PlusIcon />
            Create environment
        </Button>
    );

    return (
        <>
            <Head title="Environments" />
            <PageHeader
                title="Environments"
                description="Where your apps run. Each flag has its own switch and rules in each."
                action={create}
            />
            {environments.length === 0 ? (
                <EmptyState
                    className="mt-8"
                    icon={Square3Stack3DIcon}
                    title="No environments yet"
                    description="Create an environment, like staging or production, to give each flag its own state there."
                    action={create}
                />
            ) : (
                <TableCard className="mt-8">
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
                </TableCard>
            )}
        </>
    );
}

Index.layout = AppLayout;
