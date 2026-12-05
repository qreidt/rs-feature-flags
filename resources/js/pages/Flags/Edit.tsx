import { Head } from '@inertiajs/react';
import { Heading } from '@/components/catalyst/heading';
import AppLayout from '@/layouts/app-layout';

export default function Edit() {
    return (
        <>
            <Head title="Edit flag" />
            <Heading>Edit flag</Heading>
        </>
    );
}

Edit.layout = AppLayout;
