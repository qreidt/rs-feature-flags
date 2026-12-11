import { ArrowDownIcon, ArrowUpIcon, LockClosedIcon } from '@heroicons/react/16/solid';
import { Form, Head, router, usePage } from '@inertiajs/react';
import clsx from 'clsx';
import { Fragment, useState } from 'react';
import { BackLink } from '@/components/back-link';
import { Badge } from '@/components/catalyst/badge';
import { Button } from '@/components/catalyst/button';
import { DescriptionDetails, DescriptionList, DescriptionTerm } from '@/components/catalyst/description-list';
import { Dialog, DialogActions, DialogDescription, DialogTitle } from '@/components/catalyst/dialog';
import { Description, ErrorMessage, Field, Label } from '@/components/catalyst/fieldset';
import { Heading, Subheading } from '@/components/catalyst/heading';
import { Input, InputGroup } from '@/components/catalyst/input';
import { Switch, SwitchField } from '@/components/catalyst/switch';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/catalyst/table';
import { Code, Text, TextLink } from '@/components/catalyst/text';
import { Textarea } from '@/components/catalyst/textarea';
import { FlagTypeBadge } from '@/components/flag-type-badge';
import AppLayout from '@/layouts/app-layout';
import { describeCondition, describeReason, describeRollout, type SentencePart } from '@/lib/targeting-rules';
import type { Environment, Flag, FlagEnvironment, FlagRevision, TargetingRule } from '@/types';

const dateTime = new Intl.DateTimeFormat('en', { dateStyle: 'medium', timeStyle: 'short' });

function DefaultValue({ flag }: { flag: Flag }) {
    if (flag.value_type === 'json') {
        return <pre className="overflow-x-auto font-mono text-sm/6">{JSON.stringify(flag.default_value, null, 2)}</pre>;
    }

    return <span className="font-mono">{JSON.stringify(flag.default_value)}</span>;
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

function ServedValue({ value }: { value: unknown }) {
    return <Code className="break-all">{JSON.stringify(value)}</Code>;
}

function Parts({ parts }: { parts: SentencePart[] }) {
    return (
        <>
            {parts.map((part, index) =>
                part.code ? <Code key={index}>{part.text}</Code> : <Fragment key={index}>{part.text}</Fragment>,
            )}
        </>
    );
}

function RuleSentence({ rule }: { rule: TargetingRule }) {
    const rollout =
        rule.rollout_percentage === null ? null : (
            <Parts parts={describeRollout(rule.rollout_percentage, rule.hash_attribute)} />
        );

    if (rule.conditions.length === 0) {
        return rollout ? (
            <>
                {rollout} get <ServedValue value={rule.value} />
            </>
        ) : (
            <>
                Everyone gets <ServedValue value={rule.value} />
            </>
        );
    }

    return (
        <>
            If{' '}
            {rule.conditions.map((condition, index) => (
                <Fragment key={index}>
                    {index > 0 && ' and '}
                    <Parts parts={describeCondition(condition)} />
                </Fragment>
            ))}
            , serve <ServedValue value={rule.value} />
            {rollout && <> to {rollout}</>}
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

/** What someone who can't change an environment sees in place of the switch: the state, with nothing to press. */
function EnvironmentState({ environment, enabled }: { environment: Environment; enabled: boolean }) {
    return (
        <div>
            <div className="flex items-center justify-between gap-4">
                <span className="font-mono text-base/6 font-medium text-zinc-950 sm:text-sm/6 dark:text-white">
                    {environment.key}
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
    canChange: boolean;
    /** Someone who changes flags elsewhere, kept out of this environment by its protection. */
    locked: boolean;
};

function EnvironmentRules({ flag, environment, row, canChange, locked }: EnvironmentRulesProps) {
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
                    <Label className="font-mono">{environment.key}</Label>
                    {environment.description && <Description>{environment.description}</Description>}
                    <Switch color="green" checked={enabled} onChange={toggle} />
                </SwitchField>
            ) : (
                <EnvironmentState environment={environment} enabled={enabled} />
            )}
            {locked && (
                <Text className="mt-4 flex items-center gap-2">
                    <LockClosedIcon className="size-4 shrink-0 fill-zinc-500 dark:fill-zinc-400" />
                    <span>
                        Only admins can change <span className="font-mono">{environment.key}</span>.
                    </span>
                </Text>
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
                                            <RuleSentence rule={rule} />
                                        </p>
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
                            Everyone else gets <ServedValue value={flag.default_value} />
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
    changeable: string[];
    canEdit: boolean;
};

function Environments({ flag, revision, environments, changeable, canEdit }: EnvironmentsProps) {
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
                    {environments.map((environment) => {
                        const canChange = changeable.includes(environment.key);

                        return (
                            <EnvironmentRules
                                key={environment.id}
                                flag={flag}
                                environment={environment}
                                row={rows.get(environment.id)}
                                canChange={canChange}
                                locked={canEdit && !canChange}
                            />
                        );
                    })}
                </ul>
            )}
        </section>
    );
}

type TestAttributesProps = { flag: Flag; revision: FlagRevision; environments: Environment[] };

function TestAttributes({ flag, revision, environments }: TestAttributesProps) {
    const { evaluations } = usePage().flash;
    const keys = new Map(environments.map((environment) => [environment.id, environment.key]));
    const rows = new Map(revision.flag_environments?.map((row) => [row.environment_id, row]));

    return (
        <section className="mt-12 max-w-2xl">
            <Subheading>Test attributes</Subheading>
            <Text>
                Type a user's attributes as a JSON object to see what each environment serves them, and why. Nothing is
                saved.
            </Text>
            {/* Kept state keeps the uncontrolled textarea's text through the redirect back here. */}
            <Form
                action={`/flags/${flag.key}/evaluations`}
                method="post"
                options={{ preserveScroll: true, preserveState: true }}
                className="mt-6"
            >
                {({ errors, processing }) => (
                    <>
                        <Field>
                            <Label>Attributes</Label>
                            <Textarea
                                name="attributes"
                                rows={4}
                                className="font-mono"
                                placeholder='{"country": "BR", "plan": "pro"}'
                                invalid={Boolean(errors.attributes)}
                            />
                            {errors.attributes && <ErrorMessage>{errors.attributes}</ErrorMessage>}
                        </Field>
                        <Button type="submit" className="mt-4" disabled={processing}>
                            Evaluate
                        </Button>
                    </>
                )}
            </Form>
            {evaluations && evaluations.length > 0 && (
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

type ShowProps = {
    flag: Flag;
    /** The published revision, with its rows and their rules in order. */
    live: FlagRevision;
    environments: Environment[];
    /** Keys of the environments where the signed-in user may change this flag. */
    changeable_environments: string[];
};

export default function Show({ flag, live, environments, changeable_environments }: ShowProps) {
    const canEdit = usePage().props.auth.can.manage_flags;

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
                        )}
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
            <DescriptionList className="mt-10">
                <DescriptionTerm>Description</DescriptionTerm>
                <DescriptionDetails>
                    {flag.description ?? <span className="text-zinc-500 dark:text-zinc-400">No description</span>}
                </DescriptionDetails>
                <DescriptionTerm>Type</DescriptionTerm>
                <DescriptionDetails>{flag.value_type}</DescriptionDetails>
                <DescriptionTerm>Default value</DescriptionTerm>
                <DescriptionDetails>
                    <DefaultValue flag={flag} />
                </DescriptionDetails>
                <DescriptionTerm>Created</DescriptionTerm>
                <DescriptionDetails>{dateTime.format(new Date(flag.created_at))}</DescriptionDetails>
                <DescriptionTerm>Updated</DescriptionTerm>
                <DescriptionDetails>{dateTime.format(new Date(flag.updated_at))}</DescriptionDetails>
            </DescriptionList>
            <Environments
                flag={flag}
                revision={live}
                environments={environments}
                changeable={changeable_environments}
                canEdit={canEdit}
            />
            <TestAttributes flag={flag} revision={live} environments={environments} />
        </>
    );
}

Show.layout = AppLayout;
