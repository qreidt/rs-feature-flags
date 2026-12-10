import { Head } from '@inertiajs/react';
import { Heading } from '@/components/catalyst/heading';
import AppLayout from '@/layouts/app-layout';

export default function Index() {
    return (
        <>
            <Head title="Audit log" />
            <Heading>Audit log</Heading>
        </>
    );
}

Index.layout = AppLayout;
