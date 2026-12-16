import { CheckCircleIcon } from '@heroicons/react/24/outline';
import { Form, Head, usePage } from '@inertiajs/react';
import clsx from 'clsx';
import type { ReactNode } from 'react';
import { Card } from '@/components/card';
import { Button } from '@/components/catalyst/button';
import { Description, ErrorMessage, Field, Label } from '@/components/catalyst/fieldset';
import { Subheading } from '@/components/catalyst/heading';
import { Text } from '@/components/catalyst/text';
import { Textarea } from '@/components/catalyst/textarea';
import { DiscardDraft } from '@/components/discard-draft';
import { EmptyState } from '@/components/empty-state';
import { RevisionChanges } from '@/components/revision-changes';
import AppLayout from '@/layouts/app-layout';
import FlagLayout from '@/layouts/flag-layout';
import { crumbs, flagCrumb } from '@/lib/crumbs';
import { blockedMessage, reachText } from '@/lib/revision-changes';
import type { Change, Environment, Flag, FlagHeader, FlagRevision, GroupSummary, OpenDraft } from '@/types';

const dateTime = new Intl.DateTimeFormat('en', { dateStyle: 'medium', timeStyle: 'short' });

type Review = {
    /** With its creator. */
    draft: FlagRevision;
    /** What publishing it would change for apps. */
    changes: Change[];
    /** The keys of the environments publishing it would change. */
    reaches: string[];
    /** Who published the live revision. No name once that user is removed, or for a backfilled revision 1. */
    live: { publisher: string | null; published_at: string | null } | null;
    /** The protected environments that keep this user from publishing. Empty when they may. */
    blocked_by: string[];
};

type PublishFormProps = { flag: Flag; number: number };

function PublishForm({ flag, number }: PublishFormProps) {
    return (
        <Form action={`/flags/${flag.key}/revisions/${number}/publications`} method="post" className="mt-6">
            {({ errors, processing }) => (
                <>
                    <Field>
                        <Label>Comment</Label>
                        <Description>Optional. It stays with the revision in the history.</Description>
                        <Textarea name="comment" rows={3} invalid={Boolean(errors.comment)} />
                        {errors.comment && <ErrorMessage>{errors.comment}</ErrorMessage>}
                    </Field>
                    <Button type="submit" className="mt-6 w-full" disabled={processing}>
                        Publish revision {number}
                    </Button>
                </>
            )}
        </Form>
    );
}

type PublishPanelProps = { flag: Flag; draft: OpenDraft; live: number; review: Review; className?: string };

/** Publish with a comment, or why that can't be done. Discard is below either. */
function PublishPanel({ flag, draft, live, review: { reaches, blocked_by }, className }: PublishPanelProps) {
    const discard = <DiscardDraft flag={flag} draft={draft} live={live} className="mt-2 w-full" />;

    if (draft.changes === 0) {
        return (
            <Card className={clsx(className, 'py-4')}>
                <Subheading>Publish</Subheading>
                <Text className="mt-1">There's nothing to publish: this draft serves what revision {live} does.</Text>
                {discard}
            </Card>
        );
    }

    return (
        <Card className={clsx(className, 'py-4')}>
            <Subheading>Publish</Subheading>
            <Text className="mt-1">{reachText(reaches)}</Text>
            {blocked_by.length > 0 ? (
                <>
                    <Text id="publish-blocked" className="mt-4">
                        {blockedMessage(blocked_by)}.
                    </Text>
                    <Button className="mt-4 w-full" disabled aria-describedby="publish-blocked">
                        Publish revision {draft.number}
                    </Button>
                </>
            ) : (
                <PublishForm flag={flag} number={draft.number} />
            )}
            {discard}
        </Card>
    );
}

function Event({ at, children }: { at: string; children: ReactNode }) {
    return (
        <li className="flex flex-col gap-1 py-3 text-base/6 text-zinc-950 sm:flex-row sm:items-baseline sm:justify-between sm:gap-6 sm:text-sm/6 dark:text-white">
            <span className="min-w-0 break-words">{children}</span>
            <time dateTime={at} className="shrink-0 text-zinc-500 dark:text-zinc-400">
                {dateTime.format(new Date(at))}
            </time>
        </li>
    );
}

/** Who opened the draft, and who published what it's compared with. */
function Activity({ review: { draft, live }, number }: { review: Review; number: number }) {
    return (
        <Card className="pt-4 pb-1">
            <Subheading>Activity</Subheading>
            <ul className="mt-1 divide-y divide-zinc-950/5 dark:divide-white/5">
                <Event at={draft.created_at}>
                    {draft.creator
                        ? `${draft.creator.name} opened revision ${draft.number}`
                        : `Revision ${draft.number} opened`}
                </Event>
                {live?.published_at && (
                    <Event at={live.published_at}>
                        {live.publisher
                            ? `${live.publisher} published revision ${number}`
                            : `Revision ${number} published`}
                    </Event>
                )}
            </ul>
        </Card>
    );
}

type DraftProps = {
    flag: Flag;
    header: FlagHeader;
    /** Null while no draft is open. */
    review: Review | null;
    environments: Environment[];
    /** Every saved group, by name. */
    saved_groups: GroupSummary[];
};

export default function Draft({ flag, header, review, environments, saved_groups }: DraftProps) {
    const canEdit = usePage().props.auth.can.manage_flags;

    if (!review || !header.draft) {
        return (
            <>
                <Head title={`Review · ${flag.key}`} />
                <EmptyState
                    className="mt-8"
                    icon={CheckCircleIcon}
                    title="Nothing to review"
                    description={`No draft is open. Apps have revision ${header.live}, and changing this flag opens a draft.`}
                    action={
                        <Button outline href={`/flags/${flag.key}`}>
                            Go to Overview
                        </Button>
                    }
                />
            </>
        );
    }

    return (
        <>
            <Head title={`Review · ${flag.key}`} />
            {/* On a phone, Publish comes after the changes and before the activity. */}
            <div
                className={clsx(
                    'mt-8 grid gap-6',
                    canEdit && 'xl:grid-cols-[minmax(0,1fr)_--spacing(80)] xl:grid-rows-[auto_1fr]',
                )}
            >
                <RevisionChanges
                    title={`What changes in revision ${header.draft.number}`}
                    comparedWith={`Compared with revision ${header.live}, live now.`}
                    changes={review.changes}
                    environments={environments}
                    groups={saved_groups}
                />
                {canEdit && (
                    <PublishPanel
                        flag={flag}
                        draft={header.draft}
                        live={header.live}
                        review={review}
                        className="self-start xl:sticky xl:top-6 xl:col-start-2 xl:row-span-2 xl:row-start-1"
                    />
                )}
                <Activity review={review} number={header.live} />
            </div>
        </>
    );
}

Draft.layout = ({ flag, header }: DraftProps) => [
    [AppLayout, crumbs(flagCrumb(flag), { name: 'Review and publish' })],
    [FlagLayout, { flag, header, tab: 'review' }],
];
