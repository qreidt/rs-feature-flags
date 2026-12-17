import { PlusIcon } from '@heroicons/react/16/solid';
import { CodeBracketSquareIcon } from '@heroicons/react/24/outline';
import { Head, usePage } from '@inertiajs/react';
import { Badge } from '@/components/catalyst/badge';
import { Button } from '@/components/catalyst/button';
import { TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/catalyst/table';
import { TableCard } from '@/components/card';
import { CopyButton } from '@/components/copy-button';
import { EmptyState } from '@/components/empty-state';
import { ProjectBadge } from '@/components/project-badge';
import { PageHeader } from '@/components/page-header';
import AppLayout from '@/layouts/app-layout';
import type { SdkConnection } from '@/types';

const date = new Intl.DateTimeFormat('en', { dateStyle: 'medium' });

export default function Index({ connections }: { connections: SdkConnection[] }) {
    const { can } = usePage().props.auth;
    const create = can.manage_sdk_connections && (
        <Button href="/sdk-connections/create">
            <PlusIcon />
            Create connection
        </Button>
    );

    return (
        <>
            <Head title="SDK connections" />
            <PageHeader
                title="SDK connections"
                description="Public keys that let an app read one environment's flags."
                action={create}
            />
            {connections.length === 0 ? (
                <EmptyState
                    className="mt-8"
                    icon={CodeBracketSquareIcon}
                    title="No SDK connections yet"
                    description="A connection gives one app a public key to read one environment's flags. Create one for each app that reads them."
                    action={create}
                />
            ) : (
                <TableCard className="mt-8">
                    <TableHead>
                        <TableRow>
                            <TableHeader>Name</TableHeader>
                            <TableHeader>Environment</TableHeader>
                            <TableHeader>Client key</TableHeader>
                            <TableHeader>Created</TableHeader>
                        </TableRow>
                    </TableHead>
                    <TableBody>
                        {connections.map((connection) => (
                            <TableRow
                                key={connection.id}
                                href={`/sdk-connections/${connection.id}`}
                                title={connection.name}
                            >
                                <TableCell className="font-medium">{connection.name}</TableCell>
                                <TableCell>
                                    <div className="flex flex-wrap gap-1">
                                        <Badge className="font-mono">{connection.environment?.key}</Badge>
                                        {connection.project && <ProjectBadge project={connection.project} />}
                                    </div>
                                </TableCell>
                                <TableCell>
                                    <div className="flex items-center gap-2">
                                        <span className="font-mono">{connection.client_key}</span>
                                        {/* The row's link covers each cell, so the button sits above it. */}
                                        <CopyButton text={connection.client_key} className="relative" />
                                    </div>
                                </TableCell>
                                <TableCell className="text-zinc-500 dark:text-zinc-400">
                                    {date.format(new Date(connection.created_at))}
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
