import { Head, usePage } from '@inertiajs/react';
import clsx from 'clsx';
import { Card } from '@/components/card';
import { Button } from '@/components/catalyst/button';
import { Subheading } from '@/components/catalyst/heading';
import { Text, TextLink } from '@/components/catalyst/text';
import { EventSentence } from '@/components/event-sentence';
import { RestoreButton } from '@/components/restore-button';
import { RevisionStatusBadge } from '@/components/revision-status-badge';
import AppLayout from '@/layouts/app-layout';
import FlagLayout from '@/layouts/flag-layout';
import { describeEvent } from '@/lib/audit-events';
import { crumbs, flagCrumb } from '@/lib/crumbs';
import type { AuditEvent, Flag, FlagHeader, OpenDraft, RevisionStatus } from '@/types';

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
function RecentChanges({ flag, events, className }: { flag: Flag; events: AuditEvent[]; className?: string }) {
    return (
        <Card className={clsx(className, 'py-4')}>
            <Subheading>Recent changes</Subheading>
            {events.length === 0 ? (
                <Text className="mt-1">Nothing recorded yet.</Text>
            ) : (
                <ul className="mt-1 divide-y divide-zinc-950/5 dark:divide-white/5">
                    {events.map((event) => (
                        <li key={event.id} className="py-3 text-base/6 text-zinc-950 sm:text-sm/6 dark:text-white">
                            <p className="break-words">
                                <EventSentence parts={describeEvent(event, { subject: false })} />
                            </p>
                            <time dateTime={event.created_at} className="text-zinc-500 dark:text-zinc-400">
                                {dateTime.format(new Date(event.created_at))}
                            </time>
                        </li>
                    ))}
                </ul>
            )}
            <Text className="mt-2">
                <TextLink href={`/audit-log?flag=${flag.key}`}>See all in the audit log</TextLink>
            </Text>
        </Card>
    );
}

type IndexProps = {
    flag: Flag;
    header: FlagHeader;
    revisions: HistoryRow[];
    /** The flag's last five audit events, newest first. */
    recent_events: AuditEvent[];
};

/** Only a past published revision comes back, as the server decides too. */
const isRestorable = (flag: Flag, revision: HistoryRow) =>
    revision.status === 'published' && revision.id !== flag.published_revision_id;

type ItemProps = { flag: Flag; revision: HistoryRow; draft: OpenDraft | null; canEdit: boolean };

/** One revision: its number, status, comment, changes and people, then Review or Restore. */
function Item({ flag, revision, draft, canEdit }: ItemProps) {
    const page = `/flags/${flag.key}`;
    const isDraft = revision.status === 'draft';

    return (
        <li className="flex flex-wrap items-start justify-between gap-x-4 gap-y-2 py-4">
            <div className="min-w-0 flex-1 basis-64">
                <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
                    <Subheading level={3}>
                        <TextLink href={isDraft ? `${page}/draft` : `${page}/revisions/${revision.number}`}>
                            Revision {revision.number}
                        </TextLink>
                    </Subheading>
                    <RevisionStatusBadge flag={flag} revision={revision} />
                </div>
                {revision.comment && (
                    <p className="mt-1 text-base/6 break-words text-zinc-950 sm:text-sm/6 dark:text-white">
                        {revision.comment}
                    </p>
                )}
                <Text className="mt-1 break-words">{revision.summary}</Text>
                <Text className="mt-1">
                    {people(revision)} · {date.format(new Date(revision.published_at ?? revision.created_at))}
                </Text>
            </div>
            {isDraft && (
                <Button outline href={`${page}/draft`}>
                    Review
                </Button>
            )}
            {canEdit && isRestorable(flag, revision) && (
                <RestoreButton
                    flag={flag}
                    number={revision.number}
                    disabled={draft !== null}
                    aria-label={`Restore revision ${revision.number}`}
                    aria-describedby="restore-note"
                >
                    Restore
                </RestoreButton>
            )}
        </li>
    );
}

export default function Index({ flag, header, revisions, recent_events }: IndexProps) {
    const canEdit = usePage().props.auth.can.manage_flags;
    const anyRestorable = canEdit && revisions.some((revision) => isRestorable(flag, revision));

    return (
        <>
            <Head title={`History · ${flag.key}`} />
            <div className="mt-8 grid gap-6 xl:grid-cols-[minmax(0,1fr)_--spacing(80)]">
                <Card>
                    <div className="border-b border-zinc-950/5 py-4 dark:border-white/5">
                        <Subheading>Revisions</Subheading>
                        <Text className="mt-1">
                            Newest first. Each one lists what it changed against the revision published before it.
                        </Text>
                    </div>
                    <ol className="divide-y divide-zinc-950/5 dark:divide-white/5">
                        {revisions.map((revision) => (
                            <Item
                                key={revision.id}
                                flag={flag}
                                revision={revision}
                                draft={header.draft}
                                canEdit={canEdit}
                            />
                        ))}
                    </ol>
                    {anyRestorable && (
                        <Text id="restore-note" className="border-t border-zinc-950/5 py-4 dark:border-white/5">
                            {header.draft ? (
                                <>
                                    Discard or publish the open draft,{' '}
                                    <TextLink href={`/flags/${flag.key}/draft`}>
                                        revision {header.draft.number}
                                    </TextLink>
                                    , before you restore a revision.
                                </>
                            ) : (
                                "Restoring opens a draft with that revision's state. Apps keep the live revision until it's published."
                            )}
                        </Text>
                    )}
                </Card>
                <RecentChanges flag={flag} events={recent_events} className="self-start" />
            </div>
        </>
    );
}

Index.layout = ({ flag, header }: IndexProps) => [
    [AppLayout, crumbs(flagCrumb(flag), { name: 'History' })],
    [FlagLayout, { flag, header, tab: 'history' }],
];
