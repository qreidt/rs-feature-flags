import { Head } from '@inertiajs/react';
import { Heading } from '@/components/catalyst/heading';
import AppLayout from '@/layouts/app-layout';

export default function Show() {
    return (
        <>
            <Head title="SDK connection" />
            <Heading>SDK connection</Heading>
        </>
    );
}

Show.layout = AppLayout;
