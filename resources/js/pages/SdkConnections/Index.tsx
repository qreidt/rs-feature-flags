import { CodeBracketSquareIcon } from '@heroicons/react/24/outline';
import { Head, usePage } from '@inertiajs/react';
import { Badge } from '@/components/catalyst/badge';
import { Button } from '@/components/catalyst/button';
import { Heading } from '@/components/catalyst/heading';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/catalyst/table';
import { CopyButton } from '@/components/copy-button';
import { EmptyState } from '@/components/empty-state';
import { ProjectBadge } from '@/components/project-badge';
import AppLayout from '@/layouts/app-layout';
import type { SdkConnection } from '@/types';

const date = new Intl.DateTimeFormat('en', { dateStyle: 'medium' });

export default function Index({ connections }: { connections: SdkConnection[] }) {
    const { can } = usePage().props.auth;

    return (
        <>
            <Head title="SDK connections" />
            <div className="flex flex-wrap items-end justify-between gap-4">
                <Heading>SDK connections</Heading>
                {can.manage_sdk_connections && <Button href="/sdk-connections/create">Create connection</Button>}
            </div>
            {connections.length === 0 ? (
                <EmptyState
                    className="mt-8"
                    icon={CodeBracketSquareIcon}
                    title="No SDK connections yet"
                    description="A connection gives one app a public key to read one environment's flags. Create one for each app that reads them."
                    action={
                        can.manage_sdk_connections && <Button href="/sdk-connections/create">Create connection</Button>
                    }
                />
            ) : (
                <Table className="mt-8">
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
                </Table>
            )}
        </>
    );
}

Index.layout = AppLayout;
