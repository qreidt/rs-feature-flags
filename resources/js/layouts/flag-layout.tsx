import { ChevronDownIcon, EllipsisVerticalIcon } from '@heroicons/react/16/solid';
import { router, usePage } from '@inertiajs/react';
import { type ReactNode, useState } from 'react';
import { Badge } from '@/components/catalyst/badge';
import { Button } from '@/components/catalyst/button';
import { Dialog, DialogActions, DialogDescription, DialogTitle } from '@/components/catalyst/dialog';
import {
    Dropdown,
    DropdownButton,
    DropdownDivider,
    DropdownItem,
    DropdownLabel,
    DropdownMenu,
} from '@/components/catalyst/dropdown';
import { Heading } from '@/components/catalyst/heading';
import { Text, TextLink } from '@/components/catalyst/text';
import { DiscardDraft } from '@/components/discard-draft';
import { FlagTypeBadge } from '@/components/flag-type-badge';
import { LinkTabs } from '@/components/link-tabs';
import { type FlagTab, flagTabs, revisionPage } from '@/lib/flag-tabs';
import type { Flag, FlagHeader, OpenDraft } from '@/types';

const date = new Intl.DateTimeFormat('en', { dateStyle: 'medium' });

function StatusBadge({ draft, className }: { draft: boolean; className?: string }) {
    return (
        <Badge color={draft ? 'amber' : 'green'} className={className}>
            {draft ? 'Draft' : 'Live'}
        </Badge>
    );
}

/**
 * Which revision the page shows: the open draft, or the live one. The history has the rest.
 * Test keeps its state, so the attributes typed there run against either.
 */
function RevisionPicker({ flag, header, tab }: { flag: Flag; header: FlagHeader; tab: FlagTab }) {
    const { live, draft, viewing_live } = header;
    const page = revisionPage(flag.key, tab);
    const shown = draft && !viewing_live ? draft.number : live;

    return (
        <Dropdown>
            <DropdownButton outline aria-label={`Revision ${shown}, choose another`}>
                Revision {shown}
                <StatusBadge draft={shown === draft?.number} />
                <ChevronDownIcon />
            </DropdownButton>
            <DropdownMenu className="min-w-56" anchor="bottom end">
                {draft && (
                    <DropdownItem href={page} preserveState>
                        <DropdownLabel>Revision {draft.number}</DropdownLabel>
                        <StatusBadge draft className="col-start-5" />
                    </DropdownItem>
                )}
                <DropdownItem href={draft ? `${page}?view=live` : page} preserveState>
                    <DropdownLabel>Revision {live}</DropdownLabel>
                    <StatusBadge draft={false} className="col-start-5" />
                </DropdownItem>
                <DropdownDivider />
                <DropdownItem href={`/flags/${flag.key}/revisions`}>
                    <DropdownLabel>See all revisions</DropdownLabel>
                </DropdownItem>
            </DropdownMenu>
        </Dropdown>
    );
}

function FlagActions({ flag }: { flag: Flag }) {
    const [confirming, setConfirming] = useState(false);
    const [deleting, setDeleting] = useState(false);

    const destroy = () =>
        router.delete(`/flags/${flag.key}`, {
            onStart: () => setDeleting(true),
            onFinish: () => setDeleting(false),
        });

    return (
        <>
            <Dropdown>
                <DropdownButton outline aria-label="Flag actions">
                    <EllipsisVerticalIcon />
                </DropdownButton>
                <DropdownMenu anchor="bottom end">
                    <DropdownItem href={`/flags/${flag.key}/edit`}>
                        <DropdownLabel>Edit details</DropdownLabel>
                    </DropdownItem>
                    <DropdownItem onClick={() => setConfirming(true)}>
                        <DropdownLabel>Delete flag</DropdownLabel>
                    </DropdownItem>
                </DropdownMenu>
            </Dropdown>
            <Dialog open={confirming} onClose={setConfirming}>
                <DialogTitle>
                    Delete <span className="font-mono">{flag.key}</span>?
                </DialogTitle>
                <DialogDescription>
                    Apps that read this flag will get no value for it. This can't be undone.
                </DialogDescription>
                <DialogActions>
                    <Button plain onClick={() => setConfirming(false)}>
                        Cancel
                    </Button>
                    <Button color="red" disabled={deleting} onClick={destroy}>
                        Delete flag
                    </Button>
                </DialogActions>
            </Dialog>
        </>
    );
}

/** "no changes", "1 change" or "3 changes". */
function changeCount(changes: number): string {
    if (changes === 0) {
        return 'no changes';
    }

    return changes === 1 ? '1 change' : `${changes} changes`;
}

type DraftBarProps = { flag: Flag; draft: OpenDraft; header: FlagHeader; tab: FlagTab; canEdit: boolean };

/** The open draft: what it holds, its review, and Discard for those who change flags. */
function DraftBar({ flag, draft, header, tab, canEdit }: DraftBarProps) {
    const review = `/flags/${flag.key}/draft`;

    return (
        <div className="mt-6 flex flex-wrap items-center justify-between gap-x-4 gap-y-2 rounded-lg bg-amber-50 px-3 py-3 sm:px-4 ring-1 ring-amber-600/20 ring-inset dark:bg-amber-400/10 dark:ring-amber-400/20">
            <p className="text-base/6 text-amber-900 sm:text-sm/6 dark:text-amber-200">
                <span className="font-semibold">Draft revision {draft.number}</span> ·{' '}
                {header.viewing_live
                    ? "you're viewing the live revision, read-only while a draft is open"
                    : `${changeCount(draft.changes)} · not live yet`}
            </p>
            <div className="flex flex-wrap gap-2">
                {header.viewing_live ? (
                    <Button plain href={revisionPage(flag.key, tab)} preserveState>
                        View draft
                    </Button>
                ) : (
                    canEdit && <DiscardDraft flag={flag} draft={draft} live={header.live} />
                )}
                {canEdit ? (
                    <Button href={review}>Review and publish</Button>
                ) : (
                    <Button outline href={review}>
                        Review changes
                    </Button>
                )}
            </div>
        </div>
    );
}

type FlagLayoutProps = { flag: Flag; header: FlagHeader; tab: FlagTab; children: ReactNode };

/** The header every tab of a flag's page shares. It sits inside `AppLayout`. */
export default function FlagLayout({ flag, header, tab, children }: FlagLayoutProps) {
    const canEdit = usePage().props.auth.can.manage_flags;

    return (
        <>
            <div className="flex flex-wrap items-start justify-between gap-4">
                <div className="min-w-0">
                    <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
                        <Heading className="font-mono break-all">{flag.key}</Heading>
                        <FlagTypeBadge type={flag.value_type} />
                    </div>
                    {flag.description && <Text className="mt-1 max-w-2xl">{flag.description}</Text>}
                    <Text className="mt-1">
                        {header.project ? (
                            <TextLink href={`/flags?project=${header.project.key}`}>{header.project.name}</TextLink>
                        ) : (
                            'No project'
                        )}{' '}
                        · Created {date.format(new Date(flag.created_at))} · Updated{' '}
                        {date.format(new Date(flag.updated_at))}
                    </Text>
                </div>
                <div className="flex gap-2">
                    <RevisionPicker flag={flag} header={header} tab={tab} />
                    {canEdit && <FlagActions flag={flag} />}
                </div>
            </div>
            <LinkTabs className="mt-4" label="Flag" tabs={flagTabs(flag.key, header, tab)} />
            {/* The Review tab says all this itself. */}
            {header.draft && tab !== 'review' && (
                <DraftBar flag={flag} draft={header.draft} header={header} tab={tab} canEdit={canEdit} />
            )}
            {children}
        </>
    );
}
