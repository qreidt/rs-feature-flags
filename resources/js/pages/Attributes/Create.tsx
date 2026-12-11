import { Head } from '@inertiajs/react';
import { AttributeForm } from '@/components/attribute-form';
import { BackLink } from '@/components/back-link';
import { Heading } from '@/components/catalyst/heading';
import AppLayout from '@/layouts/app-layout';

export default function Create() {
    return (
        <>
            <Head title="Add attribute" />
            <BackLink href="/attributes">Attributes</BackLink>
            <Heading className="mt-4">Add attribute</Heading>
            <AttributeForm action="/attributes" method="post" submitLabel="Add attribute" />
        </>
    );
}

Create.layout = AppLayout;
