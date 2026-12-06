import { Head } from '@inertiajs/react';
import { BackLink } from '@/components/back-link';
import { Badge } from '@/components/catalyst/badge';
import { Button } from '@/components/catalyst/button';
import { DescriptionDetails, DescriptionList, DescriptionTerm } from '@/components/catalyst/description-list';
import { Heading } from '@/components/catalyst/heading';
import { Text } from '@/components/catalyst/text';
import { CopyButton } from '@/components/copy-button';
import AppLayout from '@/layouts/app-layout';
import type { SdkConnection } from '@/types';

const dateTime = new Intl.DateTimeFormat('en', { dateStyle: 'medium', timeStyle: 'short' });

export default function Show({ connection, endpoint }: { connection: SdkConnection; endpoint: string }) {
    return (
        <>
            <Head title={connection.name} />
            <BackLink href="/sdk-connections">SDK connections</BackLink>
            <div className="mt-4 flex flex-wrap items-center justify-between gap-4">
                <Heading>{connection.name}</Heading>
                <Button outline href={`/sdk-connections/${connection.id}/edit`}>
                    Edit
                </Button>
            </div>
            <DescriptionList className="mt-10">
                <DescriptionTerm>Name</DescriptionTerm>
                <DescriptionDetails>{connection.name}</DescriptionDetails>
                <DescriptionTerm>Environment</DescriptionTerm>
                <DescriptionDetails>
                    <Badge className="font-mono">{connection.environment?.key}</Badge>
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
                <DescriptionTerm>Endpoint</DescriptionTerm>
                <DescriptionDetails>
                    <div className="flex flex-wrap items-center gap-2">
                        <span className="font-mono break-all">{endpoint}</span>
                        <CopyButton text={endpoint} />
                    </div>
                </DescriptionDetails>
                <DescriptionTerm>Created</DescriptionTerm>
                <DescriptionDetails>{dateTime.format(new Date(connection.created_at))}</DescriptionDetails>
            </DescriptionList>
        </>
    );
}

Show.layout = AppLayout;
