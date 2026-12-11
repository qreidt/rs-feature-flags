import { Head } from '@inertiajs/react';
import { Heading } from '@/components/catalyst/heading';
import AppLayout from '@/layouts/app-layout';
import type { GroupSummary } from '@/types';

export default function Index({ groups }: { groups: GroupSummary[] }) {
    return (
        <>
            <Head title="Saved groups" />
            <Heading>Saved groups</Heading>
            <ul className="mt-8">
                {groups.map((group) => (
                    <li key={group.id}>{group.name}</li>
                ))}
            </ul>
        </>
    );
}

Index.layout = AppLayout;
