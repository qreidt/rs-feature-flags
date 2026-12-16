import { Head } from '@inertiajs/react';
import { Heading } from '@/components/catalyst/heading';
import { SavedGroupForm } from '@/components/saved-group-form';
import AppLayout from '@/layouts/app-layout';
import { crumbs } from '@/lib/crumbs';
import type { Attribute } from '@/types';

export default function Create({ attributes }: { attributes: Attribute[] }) {
    return (
        <>
            <Head title="Create saved group" />
            <Heading>Create saved group</Heading>
            <SavedGroupForm action="/saved-groups" method="post" submitLabel="Create group" attributes={attributes} />
        </>
    );
}

Create.layout = () => [AppLayout, crumbs({ name: 'Create saved group' })];
