import { Form, Head, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import clsx from 'clsx';
import { Badge } from '@/components/catalyst/badge';
import { Button } from '@/components/catalyst/button';
import { Description, ErrorMessage, Field, Label } from '@/components/catalyst/fieldset';
import { Heading, Subheading } from '@/components/catalyst/heading';
import { Text, TextLink } from '@/components/catalyst/text';
import { Textarea } from '@/components/catalyst/textarea';
import { DiscardDraft } from '@/components/discard-draft';
import { RevisionStatusBadge } from '@/components/revision-status-badge';
import { RuleSentence, ServedValue } from '@/components/rule-sentence';
import AppLayout from '@/layouts/app-layout';
import { crumbs, flagCrumb } from '@/lib/crumbs';
import { blockedMessage, changesByEnvironment, defaultValueChange, rolloutText } from '@/lib/revision-changes';
import type { Change, Environment, Flag, FlagRevision } from '@/types';

const date = new Intl.DateTimeFormat('en', { dateStyle: 'medium' });

function OnOff({ enabled }: { enabled: boolean }) {
    return <>{enabled ? 'On' : 'Off'}</>;
}

/** Struck through: what apps get today. */
function Before({ children }: { children: React.ReactNode }) {
    return <del className="text-red-700 dark:text-red-400">{children}</del>;
}

/** What apps get once this is published. */
function After({ children }: { children: React.ReactNode }) {
    return <ins className="font-semibold text-green-700 no-underline dark:text-green-400">{children}</ins>;
}

type EnvironmentChange = Exclude<Change, { kind: 'default_value' }>;

function ChangeSentence({ change }: { change: EnvironmentChange }) {
    switch (change.kind) {
        case 'switch':
            return (
                <>
                    Switch:{' '}
                    <Before>
                        <OnOff enabled={change.from} />
                    </Before>{' '}
                    →{' '}
                    <After>
                        <OnOff enabled={change.to} />
                    </After>
                </>
            );
        case 'rule_added':
            return (
                <>
                    Rule {change.number} added: <RuleSentence {...change.rule} />
                </>
            );
        case 'rule_removed':
            return (
                <>
                    Rule {change.number} removed: <RuleSentence {...change.rule} />
                </>
            );
        case 'rule_edited':
            return (
                <>
                    Rule {change.number} edited.
                    <span className="mt-1 block">
                        Was: <RuleSentence {...change.from} />
                    </span>
                    <span className="mt-1 block">
                        Now: <RuleSentence {...change.to} />
                    </span>
                </>
            );
        case 'rollout':
            return (
                <>
                    Rule {change.number} rolls out to <Before>{rolloutText(change.from)}</Before> →{' '}
                    <After>{rolloutText(change.to)}</After>
                </>
            );
        case 'rule_moved':
            return (
                <>
                    Rule {change.from} moved to {change.to}: <RuleSentence {...change.rule} />
                </>
            );
    }
}

const border: Record<EnvironmentChange['kind'], string> = {
    switch: 'border-amber-500',
    rule_added: 'border-green-600',
    rule_removed: 'border-red-600',
    rule_edited: 'border-amber-500',
    rollout: 'border-amber-500',
    rule_moved: 'border-amber-500',
};

function EnvironmentChanges({ environment, changes }: { environment: Environment; changes: EnvironmentChange[] }) {
    return (
        <li className="py-5">
            <p className="font-mono text-base/6 font-medium text-zinc-950 sm:text-sm/6 dark:text-white">
                {environment.key}
                {environment.protected && <Badge className="ml-2 font-sans">Protected</Badge>}
            </p>
            {changes.length === 0 ? (
                <Text>Unchanged</Text>
            ) : (
                <ul className="mt-3 space-y-2">
                    {changes.map((change, index) => (
                        <li
                            key={index}
                            className={clsx(
                                'rounded-r-lg border-l-[3px] bg-zinc-50 px-3 py-2 text-base/6 text-zinc-950 sm:text-sm/6 dark:bg-white/5 dark:text-white',
                                border[change.kind],
                            )}
                        >
                            <ChangeSentence change={change} />
                        </li>
                    ))}
                </ul>
            )}
        </li>
    );
}

type PublishProps = { flag: Flag; revision: FlagRevision; liveNumber: number; changes: number; blockedBy: string[] };

/** The comment and Publish, or why there's nothing to publish. Discard sits beside either. */
function Publish({ flag, revision, liveNumber, changes, blockedBy }: PublishProps) {
    const discard = <DiscardDraft flag={flag} draft={revision} liveNumber={liveNumber} changes={changes} />;

    if (changes === 0) {
        return (
            <section className="mt-10 max-w-2xl">
                <Text>There's nothing to publish: this draft serves what revision {liveNumber} does.</Text>
                <div className="mt-4">{discard}</div>
            </section>
        );
    }

    return (
        <Form
            action={`/flags/${flag.key}/revisions/${revision.number}/publications`}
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

type ShowProps = {
    flag: Flag;
    /** With its creator. */
    revision: FlagRevision;
    /** The revision published just before it, which it's compared with. Null for revision 1. */
    base: FlagRevision | null;
    /** What publishing this revision would change, against the live one. */
    changes: Change[];
    environments: Environment[];
    /** The protected environments that keep this user from publishing. Empty when they may. */
    blocked_by: string[];
    /** A past published revision, which can come back as a new draft. */
    restorable: boolean;
    /** The open draft's number, which has to go before anything is restored. */
    open_draft: number | null;
};

/** Restore, or why not yet: a restored revision opens as a draft, so an open draft goes first. */
function Restore({ flag, revision, openDraft }: { flag: Flag; revision: FlagRevision; openDraft: number | null }) {
    const [restoring, setRestoring] = useState(false);

    if (openDraft !== null) {
        return (
            <Text className="mt-10">
                Discard the open draft first:{' '}
                <TextLink href={`/flags/${flag.key}/revisions/${openDraft}`}>revision {openDraft}</TextLink>.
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
    revision,
    base,
    changes,
    environments,
    blocked_by,
    restorable,
    open_draft,
}: ShowProps) {
    const canEdit = usePage().props.auth.can.manage_flags;
    const byEnvironment = changesByEnvironment(changes);
    const defaultValue = defaultValueChange(changes);
    const isDraft = revision.status === 'draft';

    return (
        <>
            <Head title={`Revision ${revision.number} · ${flag.key}`} />
            <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
                <Heading>Revision {revision.number}</Heading>
                <RevisionStatusBadge flag={flag} revision={revision} />
            </div>
            <Text className="mt-1">
                {/* No name for a removed user, or for revision 1 of a flag from before revisions. */}
                {isDraft ? 'Opened' : 'Created'}
                {revision.creator && ` by ${revision.creator.name}`} on {date.format(new Date(revision.created_at))}.{' '}
                {comparedWith(flag, base)}
            </Text>
            <section className="mt-10 max-w-2xl">
                <Subheading>Default value</Subheading>
                <Text>
                    {defaultValue ? (
                        <>
                            <Before>
                                <ServedValue value={defaultValue.from} />
                            </Before>{' '}
                            →{' '}
                            <After>
                                <ServedValue value={defaultValue.to} />
                            </After>
                        </>
                    ) : (
                        <>
                            Unchanged, <ServedValue value={revision.default_value} />
                        </>
                    )}
                </Text>
            </section>
            <section className="mt-10 max-w-2xl">
                <Subheading>Environments</Subheading>
                <ul className="mt-2 divide-y divide-zinc-950/5 border-t border-zinc-950/5 dark:divide-white/5 dark:border-white/5">
                    {environments.map((environment) => (
                        <EnvironmentChanges
                            key={environment.id}
                            environment={environment}
                            changes={byEnvironment.get(environment.id) ?? []}
                        />
                    ))}
                </ul>
            </section>
            {restorable && canEdit && <Restore flag={flag} revision={revision} openDraft={open_draft} />}
            {isDraft && canEdit && base && (
                <Publish
                    flag={flag}
                    revision={revision}
                    liveNumber={base.number}
                    changes={changes.length}
                    blockedBy={blocked_by}
                />
            )}
        </>
    );
}

Show.layout = ({ flag, revision }: ShowProps) => [
    AppLayout,
    crumbs(
        flagCrumb(flag),
        { name: 'Revisions', href: `/flags/${flag.key}/revisions` },
        { name: `Revision ${revision.number}` },
    ),
];
