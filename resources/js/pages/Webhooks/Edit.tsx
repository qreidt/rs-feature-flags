import { Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { Button } from '@/components/catalyst/button';
import { Dialog, DialogActions, DialogDescription, DialogTitle } from '@/components/catalyst/dialog';
import { Heading } from '@/components/catalyst/heading';
import { WebhookForm } from '@/components/webhook-form';
import AppLayout from '@/layouts/app-layout';
import { crumbs } from '@/lib/crumbs';
import type { Environment, Webhook, WebhookEvent } from '@/types';

function DeleteWebhook({ webhook }: { webhook: Webhook }) {
    const [open, setOpen] = useState(false);
    const [deleting, setDeleting] = useState(false);

    const destroy = () =>
        router.delete(`/webhooks/${webhook.id}`, {
            onStart: () => setDeleting(true),
            onFinish: () => setDeleting(false),
        });

    return (
        <>
            <Button outline onClick={() => setOpen(true)}>
                Delete
            </Button>
            <Dialog open={open} onClose={setOpen}>
                <DialogTitle>Delete {webhook.name}?</DialogTitle>
                <DialogDescription>
                    It stops getting deliveries, and its secret is gone for good. This can't be undone.
                </DialogDescription>
                <DialogActions>
                    <Button plain onClick={() => setOpen(false)}>
                        Cancel
                    </Button>
                    <Button color="red" disabled={deleting} onClick={destroy}>
                        Delete webhook
                    </Button>
                </DialogActions>
            </Dialog>
        </>
    );
}

export default function Edit({
    webhook,
    environments,
    events,
}: {
    webhook: Webhook;
    environments: Environment[];
    events: WebhookEvent[];
}) {
    const page = `/webhooks/${webhook.id}`;

    return (
        <>
            <Head title={`Edit ${webhook.name}`} />
            <div className="flex flex-wrap items-center justify-between gap-4">
                <Heading>Edit webhook</Heading>
                <DeleteWebhook webhook={webhook} />
            </div>
            <WebhookForm
                webhook={webhook}
                environments={environments}
                events={events}
                action={page}
                method="put"
                submitLabel="Save changes"
                cancelHref={page}
            />
        </>
    );
}

Edit.layout = ({ webhook }: { webhook: Webhook }) => [
    AppLayout,
    crumbs({ name: webhook.name, href: `/webhooks/${webhook.id}` }, { name: 'Edit' }),
];
