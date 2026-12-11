import { Head, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { BackLink } from '@/components/back-link';
import { Badge } from '@/components/catalyst/badge';
import { Button } from '@/components/catalyst/button';
import { Dialog, DialogActions, DialogBody, DialogDescription, DialogTitle } from '@/components/catalyst/dialog';
import { Heading, Subheading } from '@/components/catalyst/heading';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/catalyst/table';
import { Text, TextLink } from '@/components/catalyst/text';
import { SavedGroupForm } from '@/components/saved-group-form';
import AppLayout from '@/layouts/app-layout';
import type { Attribute, GroupUse, SavedGroup } from '@/types';

function Revisions({ use }: { use: GroupUse }) {
    return (
        <div className="flex gap-2">
            {use.live && <Badge color="green">Live</Badge>}
            {use.draft && <Badge color="amber">Draft</Badge>}
        </div>
    );
}

function DeleteGroup({ group, uses }: { group: SavedGroup; uses: GroupUse[] }) {
    const [open, setOpen] = useState(false);
    const [deleting, setDeleting] = useState(false);

    const destroy = () =>
        router.delete(`/saved-groups/${group.key}`, {
            onStart: () => setDeleting(true),
            onFinish: () => {
                setDeleting(false);
                setOpen(false);
            },
        });

    return (
        <>
            <Button outline onClick={() => setOpen(true)}>
                Delete
            </Button>
            <Dialog open={open} onClose={setOpen}>
                <DialogTitle>Delete {group.name}?</DialogTitle>
                {uses.length > 0 ? (
                    <>
                        <DialogDescription>Remove the rules that use it first:</DialogDescription>
                        <DialogBody>
                            <ul className="list-disc space-y-1 pl-5">
                                {uses.map((use) => (
                                    <li key={`${use.flag} ${use.environment}`}>
                                        <Text>
                                            <TextLink href={`/flags/${use.flag}`} className="font-mono">
                                                {use.flag}
                                            </TextLink>{' '}
                                            in <span className="font-mono">{use.environment}</span>,{' '}
                                            {use.live && use.draft ? 'live and draft' : use.live ? 'live' : 'draft'}
                                        </Text>
                                    </li>
                                ))}
                            </ul>
                        </DialogBody>
                        <DialogActions>
                            <Button onClick={() => setOpen(false)}>Close</Button>
                        </DialogActions>
                    </>
                ) : (
                    <>
                        <DialogDescription>No rule uses it. This can't be undone.</DialogDescription>
                        <DialogActions>
                            <Button plain onClick={() => setOpen(false)}>
                                Cancel
                            </Button>
                            <Button color="red" disabled={deleting} onClick={destroy}>
                                Delete group
                            </Button>
                        </DialogActions>
                    </>
                )}
            </Dialog>
        </>
    );
}

export default function Edit({
    group,
    uses,
    attributes,
}: {
    group: SavedGroup;
    uses: GroupUse[];
    attributes: Attribute[];
}) {
    const { auth, errors } = usePage().props;
    const canEdit = auth.can.manage_saved_groups;
    // Set when a rule started using the group after this page loaded and the server refused the delete.
    const refused = errors.saved_group;

    return (
        <>
            <Head title={canEdit ? `Edit ${group.name}` : group.name} />
            <BackLink href="/saved-groups">Saved groups</BackLink>
            <div className="mt-4 flex flex-wrap items-center justify-between gap-4">
                <Heading>{canEdit ? 'Edit saved group' : group.name}</Heading>
                {canEdit && <DeleteGroup group={group} uses={uses} />}
            </div>
            {refused && (
                <div
                    role="alert"
                    className="mt-6 max-w-xl rounded-lg bg-red-50 px-4 py-3 text-sm/6 text-red-700 dark:bg-red-500/10 dark:text-red-400"
                >
                    {refused}
                </div>
            )}
            <SavedGroupForm
                group={group}
                action={`/saved-groups/${group.key}`}
                method="put"
                submitLabel="Save changes"
                attributes={attributes}
                readOnly={!canEdit}
            />
            <section className="mt-14 max-w-3xl">
                <Subheading>Used by</Subheading>
                <Text>Every flag and environment whose live revision or open draft has a rule naming this group.</Text>
                {uses.length === 0 ? (
                    <Text className="mt-4">No rules use this group.</Text>
                ) : (
                    <Table className="mt-4">
                        <TableHead>
                            <TableRow>
                                <TableHeader>Flag</TableHeader>
                                <TableHeader>Environment</TableHeader>
                                <TableHeader>In</TableHeader>
                            </TableRow>
                        </TableHead>
                        <TableBody>
                            {uses.map((use) => (
                                <TableRow
                                    key={`${use.flag} ${use.environment}`}
                                    href={`/flags/${use.flag}`}
                                    title={use.flag}
                                >
                                    <TableCell className="font-mono">{use.flag}</TableCell>
                                    <TableCell className="font-mono">{use.environment}</TableCell>
                                    <TableCell>
                                        <Revisions use={use} />
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                )}
            </section>
        </>
    );
}

Edit.layout = AppLayout;
