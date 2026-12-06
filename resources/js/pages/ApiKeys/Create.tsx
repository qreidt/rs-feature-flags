import { Head } from '@inertiajs/react';
import { Heading } from '@/components/catalyst/heading';
import AppLayout from '@/layouts/app-layout';

export default function Create() {
    return (
        <>
            <Head title="Create key" />
            <Heading>Create key</Heading>
        </>
    );
}

Create.layout = AppLayout;
