import { ArrowDownIcon, ArrowUpIcon, ExclamationTriangleIcon } from '@heroicons/react/16/solid';
import { Form, Head, router, usePage } from '@inertiajs/react';
import clsx from 'clsx';
import { useState } from 'react';
import { BackLink } from '@/components/back-link';
import { Badge } from '@/components/catalyst/badge';
import { Button } from '@/components/catalyst/button';
import { DescriptionDetails, DescriptionList, DescriptionTerm } from '@/components/catalyst/description-list';
import { Dialog, DialogActions, DialogDescription, DialogTitle } from '@/components/catalyst/dialog';
import { DiscardDraft } from '@/components/discard-draft';
import { EventSentence } from '@/components/event-sentence';
import { Description, ErrorMessage, Field, Label } from '@/components/catalyst/fieldset';
import { Heading, Subheading } from '@/components/catalyst/heading';
import { Input, InputGroup } from '@/components/catalyst/input';
import { Switch, SwitchField } from '@/components/catalyst/switch';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/catalyst/table';
import { Code, Text, TextLink } from '@/components/catalyst/text';
import { FlagTypeBadge } from '@/components/flag-type-badge';
import { RuleSentence, ServedValue, sentenceOf } from '@/components/rule-sentence';
import { TestAttributesInput } from '@/components/test-attributes-input';
import AppLayout from '@/layouts/app-layout';
import { strayAttributes } from '@/lib/attributes';
import { describeEvent } from '@/lib/audit-events';
import { describeReason } from '@/lib/targeting-rules';
import type {
    Attribute,
    AuditEvent,
    Environment,
    Flag,
    FlagEnvironment,
    FlagRevision,
    GroupSummary,
    TargetingRule,
} from '@/types';

const dateTime = new Intl.DateTimeFormat('en', { dateStyle: 'medium', timeStyle: 'short' });

function DefaultValue({ flag, value }: { flag: Flag; value: unknown }) {
    if (flag.value_type === 'json') {
        return <pre className="overflow-x-auto font-mono text-sm/6">{JSON.stringify(value, null, 2)}</pre>;
    }

    return <span className="font-mono">{JSON.stringify(value)}</span>;
}

/** "no changes", "1 change" or "3 changes". */
function changeCount(changes: number): string {
    if (changes === 0) {
        return 'no changes';
    }

    return changes === 1 ? '1 change' : `${changes} changes`;
}

type DraftBannerProps = { flag: Flag; draft: FlagRevision; live: FlagRevision; changes: number };

/** The open draft: what it holds, its review, and Discard for those who change flags. */
function DraftBanner({ flag, draft, live, changes }: DraftBannerProps) {
    const canEdit = usePage().props.auth.can.manage_flags;
    const review = `/flags/${flag.key}/revisions/${draft.number}`;

    return (
        <div className="mt-8 flex flex-wrap items-center justify-between gap-x-4 gap-y-2 rounded-lg bg-amber-50 px-4 py-3 ring-1 ring-amber-600/20 ring-inset dark:bg-amber-400/10 dark:ring-amber-400/20">
            <p className="text-base/6 text-amber-900 sm:text-sm/6 dark:text-amber-200">
                <span className="font-semibold">Draft revision {draft.number}</span> · {changeCount(changes)} · not live
                yet
            </p>
            <div className="flex flex-wrap gap-2">
                {canEdit ? (
                    <>
                        <DiscardDraft flag={flag} draft={draft} liveNumber={live.number} changes={changes} />
                        <Button href={review}>Review and publish</Button>
                    </>
                ) : (
                    <Button outline href={review}>
                        Review changes
                    </Button>
                )}
            </div>
        </div>
    );
}

/** Shown once, right after a publish. */
function PublishedNotice({ number }: { number: number }) {
    return (
        <div className="mt-8 rounded-lg bg-green-50 px-4 py-3 text-base/6 text-green-900 ring-1 ring-green-600/20 ring-inset sm:text-sm/6 dark:bg-green-400/10 dark:text-green-200 dark:ring-green-400/20">
            <span className="font-semibold">Published revision {number}.</span> Apps get it on their next request.
        </div>
    );
}

type Tab = 'draft' | 'live';

/** Draft and Live, as two tabs over the same sections. */
function RevisionTabs({
    draft,
    live,
    tab,
    onChange,
}: {
    draft: FlagRevision;
    live: FlagRevision;
    tab: Tab;
    onChange: (tab: Tab) => void;
}) {
    const tabs: [Tab, string][] = [
        ['draft', `Draft · revision ${draft.number}`],
        ['live', `Live · revision ${live.number}`],
    ];

    return (
        <div
            role="tablist"
            aria-label="Revision shown"
            className="mt-6 flex gap-6 border-b border-zinc-950/10 dark:border-white/10"
        >
            {tabs.map(([value, label]) => (
                <button
                    key={value}
                    type="button"
                    role="tab"
                    aria-selected={tab === value}
                    onClick={() => onChange(value)}
                    className={clsx(
                        '-mb-px border-b-2 py-2 text-base/6 font-medium sm:text-sm/6',
                        tab === value
                            ? 'border-zinc-950 text-zinc-950 dark:border-white dark:text-white'
                            : 'border-transparent text-zinc-500 hover:text-zinc-700 dark:text-zinc-400 dark:hover:text-zinc-200',
                    )}
                >
                    {label}
                </button>
            ))}
        </div>
    );
}

function DeleteFlag({ flag }: { flag: Flag }) {
    const [open, setOpen] = useState(false);
    const [deleting, setDeleting] = useState(false);

    const destroy = () =>
        router.delete(`/flags/${flag.key}`, {
            onStart: () => setDeleting(true),
            onFinish: () => setDeleting(false),
        });

    return (
        <>
            <Button outline onClick={() => setOpen(true)}>
                Delete
            </Button>
            <Dialog open={open} onClose={setOpen}>
                <DialogTitle>
                    Delete <span className="font-mono">{flag.key}</span>?
                </DialogTitle>
                <DialogDescription>
                    Apps that read this flag will get no value for it. This can't be undone.
                </DialogDescription>
                <DialogActions>
                    <Button plain onClick={() => setOpen(false)}>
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

/** A rollout rule's percentage, saved on its own so widening a rollout never opens the rule form. */
function RolloutControl({ url, percentage, number }: { url: string; percentage: number; number: number }) {
    return (
        <Form action={url} method="put" options={{ preserveScroll: true, preserveState: true }} className="mt-2">
            {({ errors, processing }) => (
                <Field>
                    <div data-slot="control" className="flex items-center gap-2">
                        <div className="w-24">
                            <InputGroup>
                                <Input
                                    name="rollout_percentage"
                                    defaultValue={percentage}
                                    inputMode="numeric"
                                    autoComplete="off"
                                    aria-label={`Percentage for rule ${number}`}
                                    invalid={Boolean(errors.rollout_percentage)}
                                />
                                <span data-slot="icon" className="text-center text-base/5 sm:text-sm/4">
                                    %
                                </span>
                            </InputGroup>
                        </div>
                        <Button
                            type="submit"
                            outline
                            disabled={processing}
                            aria-label={`Save rule ${number}'s percentage`}
                        >
                            Save
                        </Button>
                    </div>
                    {errors.rollout_percentage && <ErrorMessage>{errors.rollout_percentage}</ErrorMessage>}
                </Field>
            )}
        </Form>
    );
}

/** Admins publish changes to a protected environment. */
function ProtectedBadge({ environment }: { environment: Environment }) {
    return environment.protected ? <Badge className="ml-2 font-sans">Protected</Badge> : null;
}

/** What someone who can't change an environment sees in place of the switch: the state, with nothing to press. */
function EnvironmentState({ environment, enabled }: { environment: Environment; enabled: boolean }) {
    return (
        <div>
            <div className="flex items-center justify-between gap-4">
                <span className="font-mono text-base/6 font-medium text-zinc-950 sm:text-sm/6 dark:text-white">
                    {environment.key}
                    <ProtectedBadge environment={environment} />
                </span>
                <Badge color={enabled ? 'green' : 'zinc'}>{enabled ? 'On' : 'Off'}</Badge>
            </div>
            {environment.description && <Text>{environment.description}</Text>}
        </div>
    );
}

type EnvironmentRulesProps = {
    flag: Flag;
    environment: Environment;
    row?: FlagEnvironment;
    /** The shown revision's, served when no rule matches. */
    defaultValue: unknown;
    canChange: boolean;
    groups: GroupSummary[];
    attributes: Attribute[];
};

/** A rule keeps working on an attribute outside the schema; this says which ones it names. */
function StrayAttributes({ keys }: { keys: string[] }) {
    return keys.map((key) => (
        <p
            key={key}
            className="mt-1 flex items-start gap-1.5 text-base/6 text-amber-700 sm:text-sm/6 dark:text-amber-400"
        >
            <ExclamationTriangleIcon aria-hidden="true" className="mt-1 size-4 shrink-0 sm:mt-0.5" />
            <span>
                <Code>{key}</Code> isn't in the attribute schema.
            </span>
        </p>
    ));
}

function EnvironmentRules({
    flag,
    environment,
    row,
    defaultValue,
    canChange,
    groups,
    attributes,
}: EnvironmentRulesProps) {
    const enabled = row?.enabled ?? false;
    const rules = row?.targeting_rules ?? [];
    const rulesUrl = `/flags/${flag.key}/environments/${environment.key}/rules`;

    const toggle = (enabled: boolean) =>
        router.put(`/flags/${flag.key}/environments/${environment.key}`, { enabled }, { preserveScroll: true });
    const move = (rule: TargetingRule, direction: 'up' | 'down') =>
        router.put(`${rulesUrl}/${rule.id}/position`, { direction }, { preserveScroll: true });

    return (
        <li className="py-6">
            {canChange ? (
                <SwitchField>
                    <Label className="font-mono">
                        {environment.key}
                        <ProtectedBadge environment={environment} />
                    </Label>
                    {environment.description && <Description>{environment.description}</Description>}
                    <Switch color="green" checked={enabled} onChange={toggle} />
                </SwitchField>
            ) : (
                <EnvironmentState environment={environment} enabled={enabled} />
            )}
            {!enabled && <Text className="mt-4">Off. Apps get no value here, whatever the rules say.</Text>}
            <div className={clsx('mt-4', !enabled && 'opacity-50')}>
                {rules.length === 0 ? (
                    <Text>No rules. Everyone gets the default value.</Text>
                ) : (
                    <>
                        <ol className="space-y-3">
                            {rules.map((rule, index) => (
                                <li key={rule.id} className="flex gap-3">
                                    <span className="text-base/6 text-zinc-500 tabular-nums sm:text-sm/6 dark:text-zinc-400">
                                        {index + 1}.
                                    </span>
                                    <div className="min-w-0 flex-1">
                                        <p className="text-base/6 text-zinc-950 sm:text-sm/6 dark:text-white">
                                            <RuleSentence {...sentenceOf(rule)} groups={groups} />
                                        </p>
                                        <StrayAttributes keys={strayAttributes(rule, attributes)} />
                                        {rule.description && <Text>{rule.description}</Text>}
                                        {canChange && rule.rollout_percentage !== null && (
                                            <RolloutControl
                                                url={`${rulesUrl}/${rule.id}/rollout`}
                                                percentage={rule.rollout_percentage}
                                                number={index + 1}
                                            />
                                        )}
                                    </div>
                                    {/* `invisible` rather than left out, so the buttons line up from rule to rule. */}
                                    {canChange && (
                                        <div className="-my-1.5 flex shrink-0">
                                            <Button
                                                plain
                                                className={clsx(index === 0 && 'invisible')}
                                                aria-label={`Move rule ${index + 1} up`}
                                                onClick={() => move(rule, 'up')}
                                            >
                                                <ArrowUpIcon />
                                            </Button>
                                            <Button
                                                plain
                                                className={clsx(index === rules.length - 1 && 'invisible')}
                                                aria-label={`Move rule ${index + 1} down`}
                                                onClick={() => move(rule, 'down')}
                                            >
                                                <ArrowDownIcon />
                                            </Button>
                                            <Button
                                                plain
                                                href={`${rulesUrl}/${rule.id}/edit`}
                                                aria-label={`Edit rule ${index + 1}`}
                                            >
                                                Edit
                                            </Button>
                                        </div>
                                    )}
                                </li>
                            ))}
                        </ol>
                        <Text className="mt-4">
                            Everyone else gets <ServedValue value={defaultValue} />
                        </Text>
                    </>
                )}
            </div>
            {canChange && (
                <Button outline className="mt-4" href={`${rulesUrl}/create`}>
                    Add rule
                </Button>
            )}
        </li>
    );
}

type EnvironmentsProps = {
    flag: Flag;
    revision: FlagRevision;
    environments: Environment[];
    canEdit: boolean;
    groups: GroupSummary[];
    attributes: Attribute[];
};

function Environments({ flag, revision, environments, canEdit, groups, attributes }: EnvironmentsProps) {
    const rows = new Map(revision.flag_environments?.map((row) => [row.environment_id, row]));

    return (
        <section className="mt-12">
            <Subheading>Environments</Subheading>
            <Text>
                Where this flag is off, apps get no value for it and fall back to their own default. Where it's on,
                rules run in order and the first that matches serves its value.
            </Text>
            {environments.length === 0 ? (
                <Text className="mt-6">
                    No environments yet. <TextLink href="/environments">Create one</TextLink> to turn this flag on
                    somewhere.
                </Text>
            ) : (
                <ul className="mt-6 max-w-2xl divide-y divide-zinc-950/5 border-t border-zinc-950/5 dark:divide-white/5 dark:border-white/5">
                    {environments.map((environment) => (
                        <EnvironmentRules
                            key={environment.id}
                            flag={flag}
                            environment={environment}
                            row={rows.get(environment.id)}
                            defaultValue={revision.default_value}
                            canChange={canEdit}
                            groups={groups}
                            attributes={attributes}
                        />
                    ))}
                </ul>
            )}
        </section>
    );
}

type TestAttributesProps = {
    flag: Flag;
    /** The revision of the open tab, which the attributes run against. */
    revision: FlagRevision;
    /** Only with a draft open, to say which tab the results are for. */
    which?: string;
    environments: Environment[];
    /** The attribute schema. With one, the attributes are typed fields; without, a JSON textarea. */
    attributes: Attribute[];
};

function TestAttributes({ flag, revision, which, environments, attributes }: TestAttributesProps) {
    const { evaluations } = usePage().flash;
    // Results belong to the revision they ran on, so switching tabs hides them until the next run.
    const [evaluated, setEvaluated] = useState<number | null>(null);
    const keys = new Map(environments.map((environment) => [environment.id, environment.key]));
    const rows = new Map(revision.flag_environments?.map((row) => [row.environment_id, row]));

    return (
        <section className="mt-12 max-w-2xl">
            <Subheading>Test attributes</Subheading>
            <Text>
                {attributes.length > 0
                    ? "Fill in a user's attributes to see what each environment serves them, and why. Empty fields are left out."
                    : "Type a user's attributes as a JSON object to see what each environment serves them, and why."}{' '}
                Nothing is saved.{which && ` Evaluates ${which}.`}
            </Text>
            {/* Kept state keeps what the input holds through the redirect back here. */}
            <Form
                action={`/flags/${flag.key}/evaluations`}
                method="post"
                options={{ preserveScroll: true, preserveState: true }}
                onSuccess={() => setEvaluated(revision.number)}
                className="mt-6"
            >
                {({ errors, processing, clearErrors }) => (
                    <>
                        <input type="hidden" name="revision" value={revision.number} />
                        <TestAttributesInput
                            attributes={attributes}
                            error={errors.attributes}
                            onModeChange={() => clearErrors('attributes')}
                        />
                        <Button type="submit" className="mt-4" disabled={processing}>
                            Evaluate
                        </Button>
                    </>
                )}
            </Form>
            {evaluated === revision.number && evaluations && evaluations.length > 0 && (
                <Table className="mt-8">
                    <TableHead>
                        <TableRow>
                            <TableHeader>Environment</TableHeader>
                            <TableHeader>Serves</TableHeader>
                            <TableHeader>Why</TableHeader>
                        </TableRow>
                    </TableHead>
                    <TableBody>
                        {evaluations.map((evaluation) => (
                            <TableRow key={evaluation.environment_id}>
                                <TableCell className="font-mono">{keys.get(evaluation.environment_id)}</TableCell>
                                <TableCell>
                                    {evaluation.reason === 'off' ? (
                                        <span className="text-zinc-500 dark:text-zinc-400">No value</span>
                                    ) : (
                                        <ServedValue value={evaluation.value} />
                                    )}
                                </TableCell>
                                <TableCell>
                                    {describeReason(
                                        evaluation,
                                        rows.get(evaluation.environment_id)?.targeting_rules ?? [],
                                    )}
                                </TableCell>
                            </TableRow>
                        ))}
                    </TableBody>
                </Table>
            )}
        </section>
    );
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

type ShowProps = {
    flag: Flag;
    /** The published revision, with its rows and their rules in order. */
    live: FlagRevision;
    /** The open draft, loaded like `live`. Every change goes here. */
    draft: FlagRevision | null;
    /** How many changes the draft holds over `live`. */
    changes: number;
    environments: Environment[];
    /** The groups that the live and draft rules name, by name. */
    saved_groups: GroupSummary[];
    /** The attribute schema: the unarchived attributes, by key. */
    attributes: Attribute[];
    /** The flag's last five audit events, newest first. */
    recent_events: AuditEvent[];
};

export default function Show({
    flag,
    live,
    draft,
    changes,
    environments,
    saved_groups,
    attributes,
    recent_events,
}: ShowProps) {
    const canEdit = usePage().props.auth.can.manage_flags;
    const { published } = usePage().flash;
    const [tab, setTab] = useState<Tab>('draft');
    const shown = draft && tab === 'draft' ? draft : live;
    // With a draft open, the Live tab is read-only: every change goes to the draft.
    const editable = canEdit && shown === (draft ?? live);

    return (
        <>
            <Head title={flag.key} />
            <BackLink href="/flags">Flags</BackLink>
            <div className="mt-4 flex flex-wrap items-center justify-between gap-4">
                <div>
                    <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
                        <Heading className="font-mono">{flag.key}</Heading>
                        <FlagTypeBadge type={flag.value_type} />
                    </div>
                    <Text className="mt-1">
                        {flag.project ? (
                            <TextLink href={`/flags?project=${flag.project.key}`}>{flag.project.name}</TextLink>
                        ) : (
                            'No project'
                        )}{' '}
                        · Live: <TextLink href={`/flags/${flag.key}/revisions`}>revision {live.number}</TextLink>
                    </Text>
                </div>
                {canEdit && (
                    <div className="flex gap-4">
                        <Button outline href={`/flags/${flag.key}/edit`}>
                            Edit
                        </Button>
                        <DeleteFlag flag={flag} />
                    </div>
                )}
            </div>
            {published !== undefined && !draft && <PublishedNotice number={published} />}
            {draft && (
                <>
                    <DraftBanner flag={flag} draft={draft} live={live} changes={changes} />
                    <RevisionTabs draft={draft} live={live} tab={tab} onChange={setTab} />
                </>
            )}
            <DescriptionList className={draft ? 'mt-8' : 'mt-10'}>
                <DescriptionTerm>Description</DescriptionTerm>
                <DescriptionDetails>
                    {flag.description ?? <span className="text-zinc-500 dark:text-zinc-400">No description</span>}
                </DescriptionDetails>
                <DescriptionTerm>Type</DescriptionTerm>
                <DescriptionDetails>{flag.value_type}</DescriptionDetails>
                <DescriptionTerm>Default value</DescriptionTerm>
                <DescriptionDetails>
                    <DefaultValue flag={flag} value={shown.default_value} />
                </DescriptionDetails>
                <DescriptionTerm>Created</DescriptionTerm>
                <DescriptionDetails>{dateTime.format(new Date(flag.created_at))}</DescriptionDetails>
                <DescriptionTerm>Updated</DescriptionTerm>
                <DescriptionDetails>{dateTime.format(new Date(flag.updated_at))}</DescriptionDetails>
            </DescriptionList>
            <Environments
                flag={flag}
                revision={shown}
                environments={environments}
                canEdit={editable}
                groups={saved_groups}
                attributes={attributes}
            />
            <TestAttributes
                flag={flag}
                revision={shown}
                which={draft ? (shown === draft ? 'the draft' : 'the live revision') : undefined}
                environments={environments}
                attributes={attributes}
            />
            <RecentChanges flag={flag} events={recent_events} />
        </>
    );
}

Show.layout = AppLayout;
