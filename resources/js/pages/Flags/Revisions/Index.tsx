import { Head } from '@inertiajs/react';
import { TableCard } from '@/components/card';
import { Subheading } from '@/components/catalyst/heading';
import { TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/catalyst/table';
import { Text, TextLink } from '@/components/catalyst/text';
import { EventSentence } from '@/components/event-sentence';
import { RevisionStatusBadge } from '@/components/revision-status-badge';
import AppLayout from '@/layouts/app-layout';
import FlagLayout from '@/layouts/flag-layout';
import { describeEvent } from '@/lib/audit-events';
import { crumbs, flagCrumb } from '@/lib/crumbs';
import type { AuditEvent, Flag, FlagHeader, RevisionStatus } from '@/types';

const date = new Intl.DateTimeFormat('en', { dateStyle: 'medium' });
const dateTime = new Intl.DateTimeFormat('en', { dateStyle: 'medium', timeStyle: 'short' });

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

/** The flag's last five events, and the way to the rest. */
function RecentChanges({ flag, events }: { flag: Flag; events: AuditEvent[] }) {
    return (
        <section className="mt-12 max-w-2xl">
            <Subheading>Recent changes</Subheading>
            {events.length === 0 ? (
                <Text>Nothing recorded yet.</Text>
            ) : (
                <ul className="mt-4 divide-y divide-zinc-950/5 border-t border-zinc-950/5 dark:divide-white/5 dark:border-white/5">
                    {events.map((event) => (
                        <li
                            key={event.id}
                            className="flex flex-col gap-1 py-3 text-base/6 text-zinc-950 sm:flex-row sm:items-baseline sm:justify-between sm:gap-6 sm:text-sm/6 dark:text-white"
                        >
                            <span className="min-w-0 break-words">
                                <EventSentence parts={describeEvent(event, { subject: false })} />
                            </span>
                            <time dateTime={event.created_at} className="shrink-0 text-zinc-500 dark:text-zinc-400">
                                {dateTime.format(new Date(event.created_at))}
                            </time>
                        </li>
                    ))}
                </ul>
            )}
            <Text className="mt-4">
                <TextLink href={`/audit-log?flag=${flag.key}`}>See all in the audit log</TextLink>
            </Text>
        </section>
    );
}

type IndexProps = {
    flag: Flag;
    header: FlagHeader;
    revisions: HistoryRow[];
    /** The flag's last five audit events, newest first. */
    recent_events: AuditEvent[];
};

export default function Index({ flag, revisions, recent_events }: IndexProps) {
    const page = `/flags/${flag.key}`;

    return (
        <>
            <Head title={`History · ${flag.key}`} />
            <Subheading className="mt-8">Revisions</Subheading>
            <Text className="mt-1">
                Newest first. Each one lists what it changed against the revision published before it.
            </Text>
            <TableCard className="mt-6">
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
                                <TextLink
                                    href={
                                        revision.status === 'draft'
                                            ? `${page}/draft`
                                            : `${page}/revisions/${revision.number}`
                                    }
                                >
                                    {revision.number}
                                </TextLink>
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
            </TableCard>
            <RecentChanges flag={flag} events={recent_events} />
        </>
    );
}

Index.layout = ({ flag, header }: IndexProps) => [
    [AppLayout, crumbs(flagCrumb(flag), { name: 'History' })],
    [FlagLayout, { flag, header, tab: 'history' }],
];
