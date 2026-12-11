import { Head } from '@inertiajs/react';
import { Heading } from '@/components/catalyst/heading';
import AppLayout from '@/layouts/app-layout';
import type { GroupUse, SavedGroup } from '@/types';

export default function Edit({ group }: { group: SavedGroup; uses: GroupUse[] }) {
    return (
        <>
            <Head title={group.name} />
            <Heading>{group.name}</Heading>
        </>
    );
}

Edit.layout = AppLayout;
