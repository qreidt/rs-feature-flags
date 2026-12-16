import { CheckCircleIcon } from '@heroicons/react/24/outline';
import { Form, Head, usePage } from '@inertiajs/react';
import { Button } from '@/components/catalyst/button';
import { Description, ErrorMessage, Field, Label } from '@/components/catalyst/fieldset';
import { Text } from '@/components/catalyst/text';
import { Textarea } from '@/components/catalyst/textarea';
import { DiscardDraft } from '@/components/discard-draft';
import { EmptyState } from '@/components/empty-state';
import { RevisionChanges } from '@/components/revision-changes';
import AppLayout from '@/layouts/app-layout';
import FlagLayout from '@/layouts/flag-layout';
import { crumbs, flagCrumb } from '@/lib/crumbs';
import { blockedMessage } from '@/lib/revision-changes';
import type { Change, Environment, Flag, FlagHeader, FlagRevision, GroupSummary, OpenDraft } from '@/types';

const date = new Intl.DateTimeFormat('en', { dateStyle: 'medium' });

type PublishProps = { flag: Flag; draft: OpenDraft; live: number; blockedBy: string[] };

/** The comment and Publish, or why there's nothing to publish. Discard sits beside either. */
function Publish({ flag, draft, live, blockedBy }: PublishProps) {
    const discard = <DiscardDraft flag={flag} draft={draft} live={live} />;

    if (draft.changes === 0) {
        return (
            <section className="mt-10 max-w-2xl">
                <Text>There's nothing to publish: this draft serves what revision {live} does.</Text>
                <div className="mt-4">{discard}</div>
            </section>
        );
    }

    return (
        <Form
            action={`/flags/${flag.key}/revisions/${draft.number}/publications`}
            method="post"
            className="mt-10 max-w-2xl"
        >
            {({ errors, processing }) => (
                <>
                    <Field>
                        <Label>Comment</Label>
                        <Description>Optional. It stays with the revision in the history.</Description>
                        <Textarea name="comment" rows={2} invalid={Boolean(errors.comment)} />
                        {errors.comment && <ErrorMessage>{errors.comment}</ErrorMessage>}
                    </Field>
                    <div className="mt-6 flex flex-wrap items-center justify-between gap-4">
                        {discard}
                        <div className="flex flex-wrap items-center justify-end gap-x-4 gap-y-2">
                            {blockedBy.length > 0 && <Text className="text-right">{blockedMessage(blockedBy)}</Text>}
                            <Button type="submit" disabled={processing || blockedBy.length > 0}>
                                Publish
                            </Button>
                        </div>
                    </div>
                </>
            )}
        </Form>
    );
}

type DraftProps = {
    flag: Flag;
    header: FlagHeader;
    /** Null while no draft is open. */
    review: {
        /** With its creator. */
        draft: FlagRevision;
        /** What publishing it would change for apps. */
        changes: Change[];
        /** The protected environments that keep this user from publishing. Empty when they may. */
        blocked_by: string[];
    } | null;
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

    const { draft, changes, blocked_by } = review;

    return (
        <>
            <Head title={`Review · ${flag.key}`} />
            <Text className="mt-8">
                {/* No name for a removed user. */}
                Opened{draft.creator && ` by ${draft.creator.name}`} on {date.format(new Date(draft.created_at))}.
            </Text>
            <RevisionChanges
                className="mt-6"
                title={`What changes in revision ${draft.number}`}
                comparedWith={`Compared with revision ${header.live}, live now.`}
                changes={changes}
                environments={environments}
                groups={saved_groups}
            />
            {canEdit && <Publish flag={flag} draft={header.draft} live={header.live} blockedBy={blocked_by} />}
        </>
    );
}

Draft.layout = ({ flag, header }: DraftProps) => [
    [AppLayout, crumbs(flagCrumb(flag), { name: 'Review and publish' })],
    [FlagLayout, { flag, header, tab: 'review' }],
];
