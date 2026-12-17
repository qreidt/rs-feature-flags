import { PlusIcon } from '@heroicons/react/16/solid';
import { UserGroupIcon } from '@heroicons/react/24/outline';
import { Head, usePage } from '@inertiajs/react';
import { Button } from '@/components/catalyst/button';
import { TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/catalyst/table';
import { Code } from '@/components/catalyst/text';
import { TableCard } from '@/components/card';
import { EmptyState } from '@/components/empty-state';
import { PageHeader } from '@/components/page-header';
import AppLayout from '@/layouts/app-layout';
import { groupSize } from '@/lib/saved-groups';
import type { GroupSummary } from '@/types';

export default function Index({ groups }: { groups: GroupSummary[] }) {
    const { can } = usePage().props.auth;
    const create = can.manage_saved_groups && (
        <Button href="/saved-groups/create">
            <PlusIcon />
            Create group
        </Button>
    );

    return (
        <>
            <Head title="Saved groups" />
            <PageHeader
                title="Saved groups"
                description="Lists of users that any flag's rules can target by name."
                action={create}
            />
            {groups.length === 0 ? (
                <EmptyState
                    className="mt-8"
                    icon={UserGroupIcon}
                    title="No saved groups yet"
                    description="Save a list of IDs, like your beta testers, or a set of conditions, like everyone with a company email, to use in any flag's rules."
                    action={create}
                />
            ) : (
                <TableCard className="mt-8">
                    <TableHead>
                        <TableRow>
                            <TableHeader>Name</TableHeader>
                            <TableHeader>Key</TableHeader>
                            <TableHeader>Kind</TableHeader>
                            <TableHeader>Size</TableHeader>
                        </TableRow>
                    </TableHead>
                    <TableBody>
                        {groups.map((group) => (
                            <TableRow key={group.id} href={`/saved-groups/${group.key}/edit`} title={group.name}>
                                <TableCell className="font-medium">{group.name}</TableCell>
                                <TableCell className="font-mono">{group.key}</TableCell>
                                <TableCell>
                                    {group.kind === 'ids' ? (
                                        <>
                                            ID list on <Code>{group.attribute}</Code>
                                        </>
                                    ) : (
                                        'Conditions'
                                    )}
                                </TableCell>
                                <TableCell>{groupSize(group)}</TableCell>
                            </TableRow>
                        ))}
                    </TableBody>
                </TableCard>
            )}
        </>
    );
}

Index.layout = AppLayout;
