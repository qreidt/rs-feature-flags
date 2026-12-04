import { FlagIcon } from '@heroicons/react/24/outline';
import { Head } from '@inertiajs/react';
import { Button } from '@/components/catalyst/button';
import { Heading, Subheading } from '@/components/catalyst/heading';
import { Text } from '@/components/catalyst/text';
import AppLayout from '@/layouts/app-layout';

export default function Dashboard() {
    return (
        <>
            <Head title="Dashboard" />
            <Heading>Dashboard</Heading>
            <div className="mt-8 flex flex-col items-center rounded-lg border border-dashed border-zinc-950/10 px-6 py-12 text-center dark:border-white/10">
                <FlagIcon aria-hidden="true" className="size-10 text-zinc-400 dark:text-zinc-500" />
                <Subheading className="mt-4">No flags yet</Subheading>
                <Text className="mt-1">Flags you create will show up here.</Text>
                <Button href="/flags" className="mt-6">
                    Go to flags
                </Button>
            </div>
        </>
    );
}

Dashboard.layout = AppLayout;
