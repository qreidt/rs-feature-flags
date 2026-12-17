import { Head, usePage } from '@inertiajs/react';
import { EnvironmentsCard } from '@/components/environments-card';
import { RulesCard } from '@/components/rules-card';
import AppLayout from '@/layouts/app-layout';
import FlagLayout from '@/layouts/flag-layout';
import { crumbs, flagCrumb } from '@/lib/crumbs';
import type { Attribute, Environment, Flag, FlagEnvironment, FlagHeader, FlagRevision, GroupSummary } from '@/types';

/** Shown once, right after a publish. */
function PublishedNotice({ number }: { number: number }) {
    return (
        <div
            role="status"
            className="mt-6 rounded-lg bg-green-50 px-4 py-3 text-base/6 text-green-900 ring-1 ring-green-600/20 ring-inset sm:text-sm/6 dark:bg-green-400/10 dark:text-green-200 dark:ring-green-400/20"
        >
            <span className="font-semibold">Published revision {number}.</span> Apps get it on their next request.
        </div>
    );
}

type ShowProps = {
    flag: Flag;
    header: FlagHeader;
    /** The published revision, with its rows and their rules in order. */
    live: FlagRevision;
    /** The open draft, loaded like `live`. Every change goes here. */
    draft: FlagRevision | null;
    environments: Environment[];
    /** Every saved group, by name. */
    saved_groups: GroupSummary[];
    /** The attribute schema: the unarchived attributes, by key. */
    attributes: Attribute[];
};

function rowsOf(revision: FlagRevision): Map<number, FlagEnvironment> {
    return new Map(revision.flag_environments?.map((row) => [row.environment_id, row]));
}

export default function Show({ flag, header, live, draft, environments, saved_groups, attributes }: ShowProps) {
    const { published } = usePage().flash;
    const shown = draft && !header.viewing_live ? draft : live;
    const rows = rowsOf(shown);
    // With a draft open, the live revision is read-only: every change goes to the draft.
    const canChange = usePage().props.auth.can.manage_flags && !header.viewing_live;

    return (
        <>
            <Head title={flag.key} />
            {published !== undefined && !draft && <PublishedNotice number={published} />}
            <EnvironmentsCard flag={flag} environments={environments} rows={rows} canChange={canChange} />
            <RulesCard
                flag={flag}
                environments={environments}
                rows={rows}
                liveRows={shown === draft ? rowsOf(live) : null}
                defaultValue={shown.default_value}
                draft={header.draft}
                canChange={canChange}
                groups={saved_groups}
                attributes={attributes}
            />
        </>
    );
}

Show.layout = ({ flag, header }: ShowProps) => [
    [AppLayout, crumbs(flagCrumb(flag))],
    [FlagLayout, { flag, header, tab: 'overview' }],
];
