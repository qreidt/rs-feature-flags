import { Head, usePage } from '@inertiajs/react';
import { BackLink } from '@/components/back-link';
import { Badge } from '@/components/catalyst/badge';
import { Button } from '@/components/catalyst/button';
import { DescriptionDetails, DescriptionList, DescriptionTerm } from '@/components/catalyst/description-list';
import { Heading, Subheading } from '@/components/catalyst/heading';
import { Code, Text } from '@/components/catalyst/text';
import { CopyButton } from '@/components/copy-button';
import { ProjectBadge } from '@/components/project-badge';
import AppLayout from '@/layouts/app-layout';
import { sdkSnippet } from '@/lib/sdk-snippet';
import type { SdkConnection } from '@/types';

const dateTime = new Intl.DateTimeFormat('en', { dateStyle: 'medium', timeStyle: 'short' });

type Props = { connection: SdkConnection; endpoint: string; stream_endpoint: string; app_url: string };

export default function Show({ connection, endpoint, stream_endpoint, app_url }: Props) {
    const snippet = sdkSnippet(app_url, connection.client_key);
    const { can } = usePage().props.auth;

    return (
        <>
            <Head title={connection.name} />
            <BackLink href="/sdk-connections">SDK connections</BackLink>
            <div className="mt-4 flex flex-wrap items-center justify-between gap-4">
                <Heading>{connection.name}</Heading>
                {can.manage_sdk_connections && (
                    <Button outline href={`/sdk-connections/${connection.id}/edit`}>
                        Edit
                    </Button>
                )}
            </div>
            <DescriptionList className="mt-10">
                <DescriptionTerm>Name</DescriptionTerm>
                <DescriptionDetails>{connection.name}</DescriptionDetails>
                <DescriptionTerm>Environment</DescriptionTerm>
                <DescriptionDetails>
                    <Badge className="font-mono">{connection.environment?.key}</Badge>
                </DescriptionDetails>
                <DescriptionTerm>Project</DescriptionTerm>
                <DescriptionDetails>
                    {connection.project ? <ProjectBadge project={connection.project} /> : 'All projects'}
                </DescriptionDetails>
                <DescriptionTerm>Client key</DescriptionTerm>
                <DescriptionDetails>
                    <div className="flex flex-wrap items-center gap-2">
                        <span className="font-mono">{connection.client_key}</span>
                        <CopyButton text={connection.client_key} />
                    </div>
                    <Text className="mt-2">
                        This key is public. It goes into your app's code, and anyone who has it can read this
                        environment's flags and rules. Keep secrets out of rule conditions.
                    </Text>
                </DescriptionDetails>
                <DescriptionTerm>Payload URL</DescriptionTerm>
                <DescriptionDetails>
                    <div className="flex flex-wrap items-center gap-2">
                        <span className="font-mono break-all">{endpoint}</span>
                        <CopyButton text={endpoint} />
                    </div>
                </DescriptionDetails>
                <DescriptionTerm>Stream URL</DescriptionTerm>
                <DescriptionDetails>
                    <div className="flex flex-wrap items-center gap-2">
                        <span className="font-mono break-all">{stream_endpoint}</span>
                        <CopyButton text={stream_endpoint} />
                    </div>
                    <Text className="mt-2">
                        Sends the payload's ETag on connect, and a new one each time it changes.
                    </Text>
                </DescriptionDetails>
                <DescriptionTerm>Created</DescriptionTerm>
                <DescriptionDetails>{dateTime.format(new Date(connection.created_at))}</DescriptionDetails>
            </DescriptionList>
            <section className="mt-12 max-w-2xl">
                <div className="flex items-center justify-between gap-4">
                    <Subheading>Use it in your app</Subheading>
                    <CopyButton text={snippet} />
                </div>
                <Text>
                    Install the SDK from the <Code>sdk/</Code> folder of this repository. Load the flags once, then
                    check them as often as you need: checks don't call the server. With <Code>streaming</Code>,
                    published changes arrive on their own. In Node, pass <Code>EventSource</Code> from a package such as{' '}
                    <Code>eventsource</Code>.
                </Text>
                <pre className="mt-4 overflow-x-auto rounded-lg bg-zinc-50 p-4 font-mono text-sm/6 text-zinc-950 ring-1 ring-zinc-950/10 dark:bg-white/5 dark:text-white dark:ring-white/10">
                    {snippet}
                </pre>
            </section>
        </>
    );
}

Show.layout = AppLayout;
