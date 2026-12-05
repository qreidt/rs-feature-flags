import { Head } from '@inertiajs/react';
import { Heading } from '@/components/catalyst/heading';
import AppLayout from '@/layouts/app-layout';

export default function Index() {
    return (
        <>
            <Head title="Environments" />
            <Heading>Environments</Heading>
        </>
    );
}

Index.layout = AppLayout;
