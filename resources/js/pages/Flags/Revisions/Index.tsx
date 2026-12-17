import { Head } from '@inertiajs/react';
import { Heading } from '@/components/catalyst/heading';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/catalyst/table';
import { Text, TextLink } from '@/components/catalyst/text';
import { RevisionStatusBadge } from '@/components/revision-status-badge';
import AppLayout from '@/layouts/app-layout';
import { crumbs, flagCrumb } from '@/lib/crumbs';
import type { Flag, RevisionStatus } from '@/types';

const date = new Intl.DateTimeFormat('en', { dateStyle: 'medium' });

/** One revision as the history lists it, without its rows. */
type HistoryRow = {
    id: number;
    number: number;
    status: RevisionStatus;
    comment: string | null;
    /** Names, null once that user is removed or for the backfilled revision 1. */
    creator: string | null;
    publisher: string | null;
    created_at: string;
    published_at: string | null;
    /** What it changed against the revision published before it, on one line. */
    summary: string;
};

function people({ creator, publisher }: HistoryRow): string {
    // Revision 1 of a flag from before revisions has nobody's name.
    const made = creator ?? 'Unknown';

    return publisher ? `${made}, published by ${publisher}` : made;
}

export default function Index({ flag, revisions }: { flag: Flag; revisions: HistoryRow[] }) {
    const page = `/flags/${flag.key}`;

    return (
        <>
            <Head title={`Revisions · ${flag.key}`} />
            <Heading>Revisions</Heading>
            <Text className="mt-1">
                Newest first. Each one lists what it changed against the revision published before it.
            </Text>
            <Table className="mt-8">
                <TableHead>
                    <TableRow>
                        <TableHeader>#</TableHeader>
                        <TableHeader>Status</TableHeader>
                        <TableHeader>By</TableHeader>
                        <TableHeader>When</TableHeader>
                        <TableHeader>Comment</TableHeader>
                        <TableHeader>Changes</TableHeader>
                    </TableRow>
                </TableHead>
                <TableBody>
                    {revisions.map((revision) => (
                        <TableRow key={revision.id}>
                            <TableCell className="font-mono">
                                <TextLink href={`${page}/revisions/${revision.number}`}>{revision.number}</TextLink>
                            </TableCell>
                            <TableCell>
                                <RevisionStatusBadge flag={flag} revision={revision} />
                            </TableCell>
                            <TableCell className="min-w-40 whitespace-normal">{people(revision)}</TableCell>
                            <TableCell className="text-zinc-500 dark:text-zinc-400">
                                {date.format(new Date(revision.published_at ?? revision.created_at))}
                            </TableCell>
                            {/* These wrap, like the names, so long text doesn't push the table sideways. */}
                            <TableCell className="min-w-48 whitespace-normal">{revision.comment}</TableCell>
                            <TableCell className="min-w-56 whitespace-normal text-zinc-500 dark:text-zinc-400">
                                {revision.summary}
                            </TableCell>
                        </TableRow>
                    ))}
                </TableBody>
            </Table>
        </>
    );
}

Index.layout = ({ flag }: { flag: Flag }) => [AppLayout, crumbs(flagCrumb(flag), { name: 'Revisions' })];
