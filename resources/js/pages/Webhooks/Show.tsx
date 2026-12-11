import { Head } from '@inertiajs/react';
import { BackLink } from '@/components/back-link';
import { Badge } from '@/components/catalyst/badge';
import { Button } from '@/components/catalyst/button';
import { DescriptionDetails, DescriptionList, DescriptionTerm } from '@/components/catalyst/description-list';
import { Heading } from '@/components/catalyst/heading';
import { Text } from '@/components/catalyst/text';
import { CopyButton } from '@/components/copy-button';
import { eventDescriptions } from '@/components/webhook-form';
import AppLayout from '@/layouts/app-layout';
import type { Webhook } from '@/types';

const dateTime = new Intl.DateTimeFormat('en', { dateStyle: 'medium', timeStyle: 'short' });

export default function Show({ webhook, secret }: { webhook: Webhook; secret: string }) {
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
