import { Head } from '@inertiajs/react';
import { BackLink } from '@/components/back-link';
import { Heading } from '@/components/catalyst/heading';
import AppLayout from '@/layouts/app-layout';
import type { Environment, Flag } from '@/types';

export default function Create({ flag, environment }: { flag: Flag; environment: Environment }) {
    return (
        <>
            <Head title={`Add rule · ${flag.key}`} />
            <BackLink href={`/flags/${flag.key}`}>{flag.key}</BackLink>
            <Heading className="mt-4">Add rule in {environment.key}</Heading>
        </>
    );
}

Create.layout = AppLayout;
