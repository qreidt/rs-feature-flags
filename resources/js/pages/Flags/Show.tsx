import { Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { BackLink } from '@/components/back-link';
import { Button } from '@/components/catalyst/button';
import { DescriptionDetails, DescriptionList, DescriptionTerm } from '@/components/catalyst/description-list';
import { Dialog, DialogActions, DialogDescription, DialogTitle } from '@/components/catalyst/dialog';
import { Heading } from '@/components/catalyst/heading';
import { FlagTypeBadge } from '@/components/flag-type-badge';
import AppLayout from '@/layouts/app-layout';
import type { Flag } from '@/types';

const dateTime = new Intl.DateTimeFormat('en', { dateStyle: 'medium', timeStyle: 'short' });

function DefaultValue({ flag }: { flag: Flag }) {
    if (flag.value_type === 'json') {
        return <pre className="overflow-x-auto font-mono text-sm/6">{JSON.stringify(flag.default_value, null, 2)}</pre>;
    }

    return <span className="font-mono">{JSON.stringify(flag.default_value)}</span>;
}

function DeleteFlag({ flag }: { flag: Flag }) {
    const [open, setOpen] = useState(false);
    const [deleting, setDeleting] = useState(false);

    const destroy = () =>
        router.delete(`/flags/${flag.key}`, {
            onStart: () => setDeleting(true),
            onFinish: () => setDeleting(false),
        });

    return (
        <>
            <Button outline onClick={() => setOpen(true)}>
                Delete
            </Button>
            <Dialog open={open} onClose={setOpen}>
                <DialogTitle>
                    Delete <span className="font-mono">{flag.key}</span>?
                </DialogTitle>
                <DialogDescription>
                    Apps that read this flag will get no value for it. This can't be undone.
                </DialogDescription>
                <DialogActions>
                    <Button plain onClick={() => setOpen(false)}>
                        Cancel
                    </Button>
                    <Button color="red" disabled={deleting} onClick={destroy}>
                        Delete flag
                    </Button>
                </DialogActions>
            </Dialog>
        </>
    );
}

export default function Show({ flag }: { flag: Flag }) {
    return (
        <>
            <Head title={flag.key} />
            <BackLink href="/flags">Flags</BackLink>
            <div className="mt-4 flex flex-wrap items-center justify-between gap-4">
                <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
                    <Heading className="font-mono">{flag.key}</Heading>
                    <FlagTypeBadge type={flag.value_type} />
                </div>
                <div className="flex gap-4">
                    <Button outline href={`/flags/${flag.key}/edit`}>
                        Edit
                    </Button>
                    <DeleteFlag flag={flag} />
                </div>
            </div>
            <DescriptionList className="mt-10">
                <DescriptionTerm>Description</DescriptionTerm>
                <DescriptionDetails>
                    {flag.description ?? <span className="text-zinc-500 dark:text-zinc-400">No description</span>}
                </DescriptionDetails>
                <DescriptionTerm>Type</DescriptionTerm>
                <DescriptionDetails>{flag.value_type}</DescriptionDetails>
                <DescriptionTerm>Default value</DescriptionTerm>
                <DescriptionDetails>
                    <DefaultValue flag={flag} />
                </DescriptionDetails>
                <DescriptionTerm>Created</DescriptionTerm>
                <DescriptionDetails>{dateTime.format(new Date(flag.created_at))}</DescriptionDetails>
                <DescriptionTerm>Updated</DescriptionTerm>
                <DescriptionDetails>{dateTime.format(new Date(flag.updated_at))}</DescriptionDetails>
            </DescriptionList>
        </>
    );
}

Show.layout = AppLayout;
