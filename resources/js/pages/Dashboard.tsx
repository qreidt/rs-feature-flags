import { FlagIcon } from '@heroicons/react/24/outline';
import { Head } from '@inertiajs/react';
import { Button } from '@/components/catalyst/button';
import { Heading } from '@/components/catalyst/heading';
import { EmptyState } from '@/components/empty-state';
import AppLayout from '@/layouts/app-layout';

export default function Dashboard() {
    return (
        <>
            <Head title="Dashboard" />
            <Heading>Dashboard</Heading>
            <EmptyState
                className="mt-8"
                icon={FlagIcon}
                title="No flags yet"
                description="Flags you create will show up here."
                action={<Button href="/flags">Go to flags</Button>}
            />
        </>
    );
}

Dashboard.layout = AppLayout;
