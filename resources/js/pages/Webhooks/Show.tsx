import { Head, router, usePage, usePoll } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { BackLink } from '@/components/back-link';
import { Badge } from '@/components/catalyst/badge';
import { Button } from '@/components/catalyst/button';
import { DescriptionDetails, DescriptionList, DescriptionTerm } from '@/components/catalyst/description-list';
import { Dialog, DialogActions, DialogDescription, DialogTitle } from '@/components/catalyst/dialog';
import { Heading, Subheading } from '@/components/catalyst/heading';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/catalyst/table';
import { Text } from '@/components/catalyst/text';
import { CopyButton } from '@/components/copy-button';
import { eventDescriptions } from '@/components/webhook-form';
import AppLayout from '@/layouts/app-layout';
import type { Webhook, WebhookDelivery } from '@/types';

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

function SendTest({ webhook }: { webhook: Webhook }) {
    const [sending, setSending] = useState(false);

    const send = () =>
        router.post(
            `/webhooks/${webhook.id}/pings`,
            {},
            {
                preserveScroll: true,
                onStart: () => setSending(true),
                onFinish: () => setSending(false),
            },
        );

    return (
        <Button outline disabled={sending} onClick={send}>
            Send test
        </Button>
    );
}

/** Reloads the deliveries every 2 seconds while it's mounted. */
function WatchDeliveries() {
    usePoll(2000, { only: ['deliveries'] });

    return null;
}

/**
 * The test Send test just queued, and whether the page still watches for its delivery: for 10
 * seconds after each one, since the queue worker usually sends it within a second or two.
 */
function useSentPing(ping: string | undefined) {
    const [sent, setSent] = useState<string>();
    const [watching, setWatching] = useState(false);
    if (ping && ping !== sent) {
        setSent(ping);
        setWatching(true);
    }

    useEffect(() => {
        if (!sent) return;
        const timer = setTimeout(() => setWatching(false), 10_000);
        return () => clearTimeout(timer);
    }, [sent]);

    return { sent, watching };
}

function PingNotice() {
    return (
        <div className="mt-8 rounded-lg bg-green-50 px-4 py-3 text-base/6 text-green-900 ring-1 ring-green-600/20 ring-inset sm:text-sm/6 dark:bg-green-400/10 dark:text-green-200 dark:ring-green-400/20">
            <span className="font-semibold">Test event queued.</span> Its delivery shows under Deliveries once sent.
        </div>
    );
}

function DeliveryResult({ delivery }: { delivery: WebhookDelivery }) {
    if (delivery.status_code === null) {
        return (
            <div>
                <Badge color="red">No response</Badge>
                <div className="mt-1 max-w-xs text-sm/6 whitespace-normal text-zinc-500 dark:text-zinc-400">
                    {delivery.error}
                </div>
            </div>
        );
    }
    const delivered = delivery.status_code >= 200 && delivery.status_code < 300;

    return <Badge color={delivered ? 'lime' : 'red'}>{delivery.status_code}</Badge>;
}

function Deliveries({ deliveries }: { deliveries: WebhookDelivery[] }) {
    return (
        <section className="mt-14">
            <Subheading>Deliveries</Subheading>
            <Text className="mt-1">
                The last 20 attempts, newest first. A failed one is tried again after 1 minute, 5 minutes, 30 minutes
                and 2 hours, then given up.
            </Text>
            {deliveries.length === 0 ? (
                <Text className="mt-6">No deliveries yet. Send test to try this webhook.</Text>
            ) : (
                <Table className="mt-6">
                    <TableHead>
                        <TableRow>
                            <TableHeader>Event</TableHeader>
                            <TableHeader>Attempt</TableHeader>
                            <TableHeader>Result</TableHeader>
                            <TableHeader>Time</TableHeader>
                            <TableHeader>When</TableHeader>
                        </TableRow>
                    </TableHead>
                    <TableBody>
                        {deliveries.map((delivery) => (
                            <TableRow key={delivery.id}>
                                <TableCell>
                                    <div className="font-mono">{delivery.event}</div>
                                    <div className="font-mono text-xs/5 text-zinc-500 dark:text-zinc-400">
                                        {delivery.event_id}
                                    </div>
                                </TableCell>
                                <TableCell>{delivery.attempt}</TableCell>
                                <TableCell>
                                    <DeliveryResult delivery={delivery} />
                                </TableCell>
                                <TableCell className="text-zinc-500 dark:text-zinc-400">
                                    {delivery.duration_ms} ms
                                </TableCell>
                                <TableCell className="text-zinc-500 dark:text-zinc-400">
                                    {dateTime.format(new Date(delivery.created_at))}
                                </TableCell>
                            </TableRow>
                        ))}
                    </TableBody>
                </Table>
            )}
        </section>
    );
}

export default function Show({
    webhook,
    secret,
    deliveries,
}: {
    webhook: Webhook;
    secret: string;
    deliveries: WebhookDelivery[];
}) {
    const { secret_rotated, ping } = usePage().flash;
    const { sent, watching } = useSentPing(ping);

    return (
        <>
            <Head title={webhook.name} />
            <BackLink href="/webhooks">Webhooks</BackLink>
            <div className="mt-4 flex flex-wrap items-center justify-between gap-4">
                <div className="flex flex-wrap items-center gap-3">
                    <Heading>{webhook.name}</Heading>
                    {webhook.enabled ? <Badge color="lime">Enabled</Badge> : <Badge color="zinc">Disabled</Badge>}
                </div>
                <div className="flex gap-4">
                    <SendTest webhook={webhook} />
                    <Button outline href={`/webhooks/${webhook.id}/edit`}>
                        Edit
                    </Button>
                </div>
            </div>
            {secret_rotated && <RotatedNotice />}
            {sent && <PingNotice />}
            {watching && <WatchDeliveries />}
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
            <Deliveries deliveries={deliveries} />
        </>
    );
}

Show.layout = AppLayout;
