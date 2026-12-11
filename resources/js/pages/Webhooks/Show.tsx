import { Head, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { BackLink } from '@/components/back-link';
import { Badge } from '@/components/catalyst/badge';
import { Button } from '@/components/catalyst/button';
import { DescriptionDetails, DescriptionList, DescriptionTerm } from '@/components/catalyst/description-list';
import { Dialog, DialogActions, DialogDescription, DialogTitle } from '@/components/catalyst/dialog';
import { Heading } from '@/components/catalyst/heading';
import { Text } from '@/components/catalyst/text';
import { CopyButton } from '@/components/copy-button';
import { eventDescriptions } from '@/components/webhook-form';
import AppLayout from '@/layouts/app-layout';
import type { Webhook } from '@/types';

const dateTime = new Intl.DateTimeFormat('en', { dateStyle: 'medium', timeStyle: 'short' });

function RotateSecret({ webhook }: { webhook: Webhook }) {
    const [open, setOpen] = useState(false);
    const [rotating, setRotating] = useState(false);

    const rotate = () =>
        router.put(
            `/webhooks/${webhook.id}/secret`,
            {},
            {
                onStart: () => setRotating(true),
                onFinish: () => {
                    setRotating(false);
                    setOpen(false);
                },
            },
        );

    return (
        <>
            <Button outline onClick={() => setOpen(true)}>
                Rotate
            </Button>
            <Dialog open={open} onClose={setOpen}>
                <DialogTitle>Rotate the secret of {webhook.name}?</DialogTitle>
                <DialogDescription>
                    Deliveries are signed with a new secret from now on. The receiver rejects them until it has the new
                    one, so update it right away.
                </DialogDescription>
                <DialogActions>
                    <Button plain onClick={() => setOpen(false)}>
                        Cancel
                    </Button>
                    <Button color="red" disabled={rotating} onClick={rotate}>
                        Rotate secret
                    </Button>
                </DialogActions>
            </Dialog>
        </>
    );
}

function RotatedNotice() {
    return (
        <div className="mt-8 rounded-lg bg-green-50 px-4 py-3 text-base/6 text-green-900 ring-1 ring-green-600/20 ring-inset sm:text-sm/6 dark:bg-green-400/10 dark:text-green-200 dark:ring-green-400/20">
            <span className="font-semibold">Secret rotated.</span> Give the new secret to the receiver.
        </div>
    );
}

export default function Show({ webhook, secret }: { webhook: Webhook; secret: string }) {
    const { secret_rotated } = usePage().flash;

    return (
        <>
            <Head title={webhook.name} />
            <BackLink href="/webhooks">Webhooks</BackLink>
            <div className="mt-4 flex flex-wrap items-center justify-between gap-4">
                <div className="flex flex-wrap items-center gap-3">
                    <Heading>{webhook.name}</Heading>
                    {webhook.enabled ? <Badge color="lime">Enabled</Badge> : <Badge color="zinc">Disabled</Badge>}
                </div>
                <Button outline href={`/webhooks/${webhook.id}/edit`}>
                    Edit
                </Button>
            </div>
            {secret_rotated && <RotatedNotice />}
            <DescriptionList className="mt-10">
                <DescriptionTerm>URL</DescriptionTerm>
                <DescriptionDetails>
                    <span className="font-mono break-all">{webhook.url}</span>
                </DescriptionDetails>
                <DescriptionTerm>Environment</DescriptionTerm>
                <DescriptionDetails>
                    {webhook.environment ? (
                        <Badge className="font-mono">{webhook.environment.key}</Badge>
                    ) : (
                        'All environments'
                    )}
                </DescriptionDetails>
                <DescriptionTerm>Events</DescriptionTerm>
                <DescriptionDetails>
                    <ul className="flex flex-col gap-2">
                        {webhook.events.map((event) => (
                            <li key={event}>
                                <span className="font-mono">{event}</span>
                                <Text>{eventDescriptions[event]}</Text>
                            </li>
                        ))}
                    </ul>
                </DescriptionDetails>
                <DescriptionTerm>Signing secret</DescriptionTerm>
                <DescriptionDetails>
                    <div className="flex flex-wrap items-center gap-2">
                        <span className="font-mono break-all">{secret}</span>
                        <CopyButton text={secret} />
                        <RotateSecret webhook={webhook} />
                    </div>
                    <Text className="mt-2">
                        Each delivery is signed with this secret. Give it to the receiver so it can check that a
                        delivery came from here.
                    </Text>
                </DescriptionDetails>
                <DescriptionTerm>Created</DescriptionTerm>
                <DescriptionDetails>{dateTime.format(new Date(webhook.created_at))}</DescriptionDetails>
            </DescriptionList>
        </>
    );
}

Show.layout = AppLayout;
