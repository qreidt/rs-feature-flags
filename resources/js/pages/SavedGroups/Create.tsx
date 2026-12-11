import { Head } from '@inertiajs/react';
import { BackLink } from '@/components/back-link';
import { Heading } from '@/components/catalyst/heading';
import { SavedGroupForm } from '@/components/saved-group-form';
import AppLayout from '@/layouts/app-layout';
import type { Attribute } from '@/types';

export default function Create({ attributes }: { attributes: Attribute[] }) {
    return (
        <>
            <Head title="Create saved group" />
            <BackLink href="/saved-groups">Saved groups</BackLink>
            <Heading className="mt-4">Create saved group</Heading>
            <SavedGroupForm action="/saved-groups" method="post" submitLabel="Create group" attributes={attributes} />
        </>
    );
}

Create.layout = AppLayout;
