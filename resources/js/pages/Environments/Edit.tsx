import { Head } from '@inertiajs/react';
import { Heading } from '@/components/catalyst/heading';
import AppLayout from '@/layouts/app-layout';

export default function Edit() {
    return (
        <>
            <Head title="Edit environment" />
            <Heading>Edit environment</Heading>
        </>
    );
}

Edit.layout = AppLayout;
