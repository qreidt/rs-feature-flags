import { Head } from '@inertiajs/react';
import { Heading } from '@/components/catalyst/heading';
import AppLayout from '@/layouts/app-layout';

export default function Index() {
    return (
        <>
            <Head title="SDK connections" />
            <Heading>SDK connections</Heading>
        </>
    );
}

Index.layout = AppLayout;
