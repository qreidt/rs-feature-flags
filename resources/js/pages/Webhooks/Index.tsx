import { BellAlertIcon } from '@heroicons/react/24/outline';
import { Head } from '@inertiajs/react';
import { Badge } from '@/components/catalyst/badge';
import { Button } from '@/components/catalyst/button';
import { Heading } from '@/components/catalyst/heading';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/catalyst/table';
import { EmptyState } from '@/components/empty-state';
import AppLayout from '@/layouts/app-layout';
import type { Webhook } from '@/types';

export default function Index({ webhooks }: { webhooks: Webhook[] }) {
    return (
        <>
            <Head title="Webhooks" />
            <div className="flex flex-wrap items-end justify-between gap-4">
                <Heading>Webhooks</Heading>
                <Button href="/webhooks/create">Add webhook</Button>
            </div>
            {webhooks.length === 0 ? (
                <EmptyState
                    className="mt-8"
                    icon={BellAlertIcon}
                    title="No webhooks yet"
                    description="A webhook tells another system, such as a deploy bot or a cache purge, when flags change. Each delivery is signed, so it can check where it came from."
                    action={<Button href="/webhooks/create">Add webhook</Button>}
                />
            ) : (
                <Table className="mt-8">
                    <TableHead>
                        <TableRow>
                            <TableHeader>Name</TableHeader>
                            <TableHeader>URL</TableHeader>
                            <TableHeader>Environment</TableHeader>
                            <TableHeader>Events</TableHeader>
                        </TableRow>
                    </TableHead>
                    <TableBody>
                        {webhooks.map((webhook) => (
                            <TableRow key={webhook.id} href={`/webhooks/${webhook.id}`} title={webhook.name}>
                                <TableCell>
                                    <div className="flex items-center gap-2">
                                        <span className="font-medium">{webhook.name}</span>
                                        {webhook.enabled ? (
                                            <Badge color="lime">Enabled</Badge>
                                        ) : (
                                            <Badge color="zinc">Disabled</Badge>
                                        )}
                                    </div>
                                </TableCell>
                                <TableCell className="max-w-xs truncate font-mono text-zinc-500 dark:text-zinc-400">
                                    {webhook.url}
                                </TableCell>
                                <TableCell>
                                    {webhook.environment ? (
                                        <Badge className="font-mono">{webhook.environment.key}</Badge>
                                    ) : (
                                        <span className="text-zinc-500 dark:text-zinc-400">All environments</span>
                                    )}
                                </TableCell>
                                <TableCell>
                                    <div className="flex flex-col gap-1 font-mono text-sm/6">
                                        {webhook.events.map((event) => (
                                            <span key={event}>{event}</span>
                                        ))}
                                    </div>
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
