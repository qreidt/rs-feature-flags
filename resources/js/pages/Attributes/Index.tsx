import { PlusIcon } from '@heroicons/react/16/solid';
import { TagIcon } from '@heroicons/react/24/outline';
import { Head, router, usePage } from '@inertiajs/react';
import { Badge } from '@/components/catalyst/badge';
import { Button } from '@/components/catalyst/button';
import { Subheading } from '@/components/catalyst/heading';
import { TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/catalyst/table';
import { Text, TextLink } from '@/components/catalyst/text';
import { TableCard } from '@/components/card';
import { DataTypeBadge } from '@/components/data-type-badge';
import { EmptyState } from '@/components/empty-state';
import { PageHeader } from '@/components/page-header';
import AppLayout from '@/layouts/app-layout';
import { describeUse } from '@/lib/attributes';
import type { AttributeRow } from '@/types';

function Key({ row }: { row: AttributeRow }) {
    return (
        <span className="flex flex-wrap items-center gap-2">
            <span className="font-mono">{row.key}</span>
            {row.identifier && <Badge color="blue">Identifier</Badge>}
        </span>
    );
}

/** Sends the saved values back with `archived` off, as the edit page's Unarchive does. */
function unarchive(row: AttributeRow) {
    router.put(
        `/attributes/${row.key}`,
        {
            description: row.description ?? '',
            enum_values: row.enum_values.join('\n'),
            identifier: row.identifier,
            archived: false,
        },
        { preserveScroll: true },
    );
}

export default function Index({ attributes }: { attributes: AttributeRow[] }) {
    const { can } = usePage().props.auth;
    const create = can.manage_attributes && (
        <Button href="/attributes/create">
            <PlusIcon />
            Add attribute
        </Button>
    );
    const active = attributes.filter((row) => !row.archived);
    const archived = attributes.filter((row) => row.archived);

    return (
        <>
            <Head title="Attributes" />
            <PageHeader
                title="Attributes"
                description="What your apps say about a user, for rules to match on."
                action={create}
            />
            {attributes.length === 0 ? (
                <EmptyState
                    className="mt-8"
                    icon={TagIcon}
                    title="No attributes declared"
                    description="Rules take any attribute name until you declare the first one. Declare the attributes your apps send, with their types, and the rule form offers only those."
                    action={create}
                />
            ) : (
                <>
                    {active.length === 0 ? (
                        <Text className="mt-8">Every attribute is archived, so rules take any attribute name.</Text>
                    ) : (
                        <TableCard className="mt-8">
                            <TableHead>
                                <TableRow>
                                    <TableHeader>Key</TableHeader>
                                    <TableHeader>Type</TableHeader>
                                    <TableHeader>Description</TableHeader>
                                    <TableHeader>Used by</TableHeader>
                                </TableRow>
                            </TableHead>
                            <TableBody>
                                {active.map((row) => (
                                    <TableRow key={row.id} href={`/attributes/${row.key}/edit`} title={row.key}>
                                        <TableCell>
                                            <Key row={row} />
                                        </TableCell>
                                        <TableCell>
                                            <DataTypeBadge type={row.data_type} />
                                        </TableCell>
                                        <TableCell className="text-zinc-500">{row.description}</TableCell>
                                        <TableCell>{describeUse(row)}</TableCell>
                                    </TableRow>
                                ))}
                            </TableBody>
                        </TableCard>
                    )}
                    {archived.length > 0 && (
                        <section className="mt-14">
                            <Subheading>Archived</Subheading>
                            <Text>Left out of the rule form. Rules that already use them keep working.</Text>
                            <TableCard className="mt-4">
                                <TableHead>
                                    <TableRow>
                                        <TableHeader>Key</TableHeader>
                                        <TableHeader>Type</TableHeader>
                                        <TableHeader>Description</TableHeader>
                                        <TableHeader>Used by</TableHeader>
                                        {can.manage_attributes && (
                                            <TableHeader>
                                                <span className="sr-only">Actions</span>
                                            </TableHeader>
                                        )}
                                    </TableRow>
                                </TableHead>
                                <TableBody>
                                    {archived.map((row) => (
                                        <TableRow key={row.id}>
                                            <TableCell>
                                                <span className="flex flex-wrap items-center gap-2">
                                                    <TextLink
                                                        href={`/attributes/${row.key}/edit`}
                                                        className="font-mono"
                                                    >
                                                        {row.key}
                                                    </TextLink>
                                                    {row.identifier && <Badge color="blue">Identifier</Badge>}
                                                </span>
                                            </TableCell>
                                            <TableCell>
                                                <DataTypeBadge type={row.data_type} />
                                            </TableCell>
                                            <TableCell className="text-zinc-500">{row.description}</TableCell>
                                            <TableCell>{describeUse(row)}</TableCell>
                                            {can.manage_attributes && (
                                                <TableCell className="text-right">
                                                    <Button plain onClick={() => unarchive(row)}>
                                                        Unarchive
                                                    </Button>
                                                </TableCell>
                                            )}
                                        </TableRow>
                                    ))}
                                </TableBody>
                            </TableCard>
                        </section>
                    )}
                </>
            )}
        </>
    );
}

Index.layout = AppLayout;
