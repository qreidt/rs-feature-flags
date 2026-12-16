import { Head } from '@inertiajs/react';
import { AttributeForm } from '@/components/attribute-form';
import { Heading } from '@/components/catalyst/heading';
import AppLayout from '@/layouts/app-layout';
import { crumbs } from '@/lib/crumbs';

export default function Create() {
    return (
        <>
            <Head title="Add attribute" />
            <Heading>Add attribute</Heading>
            <AttributeForm action="/attributes" method="post" submitLabel="Add attribute" />
        </>
    );
}

Create.layout = () => [AppLayout, crumbs({ name: 'Add attribute' })];
