import { Head, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { Button } from '@/components/catalyst/button';
import { Subheading } from '@/components/catalyst/heading';
import { Text, TextLink } from '@/components/catalyst/text';
import { RevisionChanges } from '@/components/revision-changes';
import { RevisionStatusBadge } from '@/components/revision-status-badge';
import AppLayout from '@/layouts/app-layout';
import FlagLayout from '@/layouts/flag-layout';
import { crumbs, flagCrumb } from '@/lib/crumbs';
import type { Change, Environment, Flag, FlagHeader, FlagRevision, GroupSummary, OpenDraft } from '@/types';

const date = new Intl.DateTimeFormat('en', { dateStyle: 'medium' });

type ShowProps = {
    flag: Flag;
    header: FlagHeader;
    /** With its creator. */
    revision: FlagRevision;
    /** The revision published just before it, which it's compared with. Null for revision 1. */
    base: FlagRevision | null;
    /** What it changed against `base`. */
    changes: Change[];
    environments: Environment[];
    /** Every saved group, by name. */
    saved_groups: GroupSummary[];
    /** A past published revision, which can come back as a new draft. */
    restorable: boolean;
};

/** Restore, or why not yet: a restored revision opens as a draft, so an open draft goes first. */
function Restore({ flag, revision, draft }: { flag: Flag; revision: FlagRevision; draft: OpenDraft | null }) {
    const [restoring, setRestoring] = useState(false);

    if (draft) {
        return (
            <Text className="mt-10">
                Discard the open draft first:{' '}
                <TextLink href={`/flags/${flag.key}/draft`}>revision {draft.number}</TextLink>.
            </Text>
        );
    }

    const restore = () =>
        router.post(
            `/flags/${flag.key}/revisions/${revision.number}/restorations`,
            {},
            {
                onStart: () => setRestoring(true),
                onFinish: () => setRestoring(false),
            },
        );

    return (
        <section className="mt-10 max-w-2xl">
            <Text>
                Restoring opens a draft with this revision's state. Apps keep the live revision until it's published.
            </Text>
            <Button outline className="mt-4" disabled={restoring} onClick={restore}>
                Restore this revision
            </Button>
        </section>
    );
}

function comparedWith(flag: Flag, base: FlagRevision | null): string {
    if (!base) {
        return "The flag's first revision.";
    }

    return `Compared with revision ${base.number}, ${base.id === flag.published_revision_id ? 'live' : 'published before it'}.`;
}

export default function Show({
    flag,
    header,
    revision,
    base,
    changes,
    environments,
    saved_groups,
    restorable,
}: ShowProps) {
    const canEdit = usePage().props.auth.can.manage_flags;

    return (
        <>
            <Head title={`Revision ${revision.number} · ${flag.key}`} />
            <div className="mt-8 flex flex-wrap items-center gap-x-4 gap-y-2">
                <Subheading>Revision {revision.number}</Subheading>
                <RevisionStatusBadge flag={flag} revision={revision} />
            </div>
            <Text className="mt-1">
                {/* No name for a removed user, or for revision 1 of a flag from before revisions. */}
                Created
                {revision.creator && ` by ${revision.creator.name}`} on {date.format(new Date(revision.created_at))}.
            </Text>
            <RevisionChanges
                className="mt-6 max-w-3xl"
                title="What it changed"
                comparedWith={comparedWith(flag, base)}
                changes={changes}
                environments={environments}
                groups={saved_groups}
            />
            {restorable && canEdit && <Restore flag={flag} revision={revision} draft={header.draft} />}
        </>
    );
}

Show.layout = ({ flag, header, revision }: ShowProps) => [
    [
        AppLayout,
        crumbs(
            flagCrumb(flag),
            { name: 'History', href: `/flags/${flag.key}/revisions` },
            { name: `Revision ${revision.number}` },
        ),
    ],
    [FlagLayout, { flag, header, tab: 'history' }],
];
