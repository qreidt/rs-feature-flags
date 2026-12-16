import { PlusIcon } from '@heroicons/react/16/solid';
import { KeyIcon } from '@heroicons/react/24/outline';
import { Head, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { Badge } from '@/components/catalyst/badge';
import { Button } from '@/components/catalyst/button';
import { Dialog, DialogActions, DialogDescription, DialogTitle } from '@/components/catalyst/dialog';
import { Subheading } from '@/components/catalyst/heading';
import { TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/catalyst/table';
import { Text } from '@/components/catalyst/text';
import { TableCard } from '@/components/card';
import { CopyButton } from '@/components/copy-button';
import { EmptyState } from '@/components/empty-state';
import { ProjectBadge } from '@/components/project-badge';
import { evaluationCurl } from '@/lib/evaluation-curl';
import { PageHeader } from '@/components/page-header';
import AppLayout from '@/layouts/app-layout';
import type { ApiKey, IssuedKey } from '@/types';

const date = new Intl.DateTimeFormat('en', { dateStyle: 'medium' });

function IssuedKeyCallout({ issued, appUrl }: { issued: IssuedKey; appUrl: string }) {
    const curl = evaluationCurl(appUrl, issued.secret);

    return (
        <div className="mt-8 rounded-lg bg-green-50 p-4 ring-1 ring-green-600/20 dark:bg-green-500/10 dark:ring-green-500/25">
            <Subheading>{issued.name}</Subheading>
            <Text className="mt-1">Copy this key now. You won't see it again.</Text>
            <div className="mt-3 flex flex-wrap items-center gap-2">
                <code className="min-w-0 rounded-md bg-white px-2 py-1 font-mono text-sm break-all text-zinc-950 ring-1 ring-zinc-950/10 dark:bg-zinc-900 dark:text-white dark:ring-white/10">
                    {issued.secret}
                </code>
                <CopyButton text={issued.secret} />
            </div>
            <div className="mt-4 flex items-center justify-between gap-4">
                <Text>Try it:</Text>
                <CopyButton text={curl} />
            </div>
            <pre className="mt-2 overflow-x-auto rounded-lg bg-white p-4 font-mono text-sm/6 text-zinc-950 ring-1 ring-zinc-950/10 dark:bg-zinc-900 dark:text-white dark:ring-white/10">
                {curl}
            </pre>
        </div>
    );
}

function DeleteKey({ apiKey }: { apiKey: ApiKey }) {
    const [open, setOpen] = useState(false);
    const [deleting, setDeleting] = useState(false);

    const destroy = () =>
        router.delete(`/api-keys/${apiKey.id}`, {
            onStart: () => setDeleting(true),
            onFinish: () => setDeleting(false),
        });

    return (
        <>
            <Button outline onClick={() => setOpen(true)}>
                Delete
            </Button>
            <Dialog open={open} onClose={setOpen}>
                <DialogTitle>Delete {apiKey.name}?</DialogTitle>
                <DialogDescription>
                    Backends using this key in {apiKey.environment?.key} get a 401 from their next request. This can't
                    be undone.
                </DialogDescription>
                <DialogActions>
                    <Button plain onClick={() => setOpen(false)}>
                        Cancel
                    </Button>
                    <Button color="red" disabled={deleting} onClick={destroy}>
                        Delete key
                    </Button>
                </DialogActions>
            </Dialog>
        </>
    );
}

export default function Index({ keys, app_url }: { keys: ApiKey[]; app_url: string }) {
    const { issued_key } = usePage().flash;
    const { can } = usePage().props.auth;
    const create = can.manage_api_keys && (
        <Button href="/api-keys/create">
            <PlusIcon />
            Create key
        </Button>
    );

    return (
        <>
            <Head title="API keys" />
            <PageHeader
                title="API keys"
                description="Secret keys that let a backend evaluate flags in one environment."
                action={create}
            />
            {issued_key && <IssuedKeyCallout issued={issued_key} appUrl={app_url} />}
            {keys.length === 0 ? (
                <EmptyState
                    className="mt-8"
                    icon={KeyIcon}
                    title="No API keys yet"
                    description="An API key lets one backend evaluate flags in one environment. Create one for each service that asks."
                    action={create}
                />
            ) : (
                <TableCard className="mt-8">
                    <TableHead>
                        <TableRow>
                            <TableHeader>Name</TableHeader>
                            <TableHeader>Environment</TableHeader>
                            <TableHeader>Key</TableHeader>
                            <TableHeader>Created</TableHeader>
                            {can.manage_api_keys && (
                                <TableHeader>
                                    <span className="sr-only">Actions</span>
                                </TableHeader>
                            )}
                        </TableRow>
                    </TableHead>
                    <TableBody>
                        {keys.map((apiKey) => (
                            <TableRow key={apiKey.id}>
                                <TableCell className="font-medium">{apiKey.name}</TableCell>
                                <TableCell>
                                    <div className="flex flex-wrap gap-1">
                                        <Badge className="font-mono">{apiKey.environment?.key}</Badge>
                                        {apiKey.project && <ProjectBadge project={apiKey.project} />}
                                    </div>
                                </TableCell>
                                <TableCell className="font-mono">{apiKey.prefix}…</TableCell>
                                <TableCell className="text-zinc-500 dark:text-zinc-400">
                                    {date.format(new Date(apiKey.created_at))}
                                </TableCell>
                                {can.manage_api_keys && (
                                    <TableCell className="text-right">
                                        <DeleteKey apiKey={apiKey} />
                                    </TableCell>
                                )}
                            </TableRow>
                        ))}
                    </TableBody>
                </TableCard>
            )}
        </>
    );
}

Index.layout = AppLayout;
