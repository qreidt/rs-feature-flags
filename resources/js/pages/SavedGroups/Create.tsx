import { Head } from '@inertiajs/react';
import { Heading } from '@/components/catalyst/heading';
import AppLayout from '@/layouts/app-layout';

export default function Create() {
    return (
        <>
            <Head title="Create saved group" />
            <Heading>Create saved group</Heading>
        </>
    );
}

Create.layout = AppLayout;
