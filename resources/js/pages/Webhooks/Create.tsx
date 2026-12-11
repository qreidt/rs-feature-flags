import { Head } from '@inertiajs/react';
import { BackLink } from '@/components/back-link';
import { Heading } from '@/components/catalyst/heading';
import { WebhookForm } from '@/components/webhook-form';
import AppLayout from '@/layouts/app-layout';
import type { Environment, WebhookEvent } from '@/types';

export default function Create({ environments, events }: { environments: Environment[]; events: WebhookEvent[] }) {
    return (
        <>
            <Head title="Add webhook" />
            <BackLink href="/webhooks">Webhooks</BackLink>
            <Heading className="mt-4">Add webhook</Heading>
            <WebhookForm
                environments={environments}
                events={events}
                action="/webhooks"
                method="post"
                submitLabel="Add webhook"
                cancelHref="/webhooks"
            />
        </>
    );
}

Create.layout = AppLayout;
