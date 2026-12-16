import { ArrowDownIcon, ArrowUpIcon, ExclamationTriangleIcon } from '@heroicons/react/16/solid';
import { Form, router } from '@inertiajs/react';
import { Fragment, useState } from 'react';
import { Badge } from '@/components/catalyst/badge';
import { Button } from '@/components/catalyst/button';
import { ErrorMessage, Field } from '@/components/catalyst/fieldset';
import { Subheading } from '@/components/catalyst/heading';
import { Code } from '@/components/catalyst/text';
import { FlagValue } from '@/components/flag-value';
import { PercentageInput } from '@/components/percentage-input';
import { RuleDialog } from '@/components/rule-dialog';
import { Parts } from '@/components/rule-sentence';
import { strayAttributes } from '@/lib/attributes';
import type { RuleMark } from '@/lib/rule-marks';
import { describeCondition, describeRollout, percentageOf, ruleTitle } from '@/lib/targeting-rules';
import type { Attribute, Flag, GroupSummary, OpenDraft, TargetingRule } from '@/types';

/** How many values of a list a card shows before "and N more". The rule form has them all. */
const VALUES_SHOWN = 4;

function RolloutBar({ percentage }: { percentage: number }) {
    return (
        <div
            aria-hidden="true"
            className="h-2 max-w-50 min-w-25 flex-1 overflow-hidden rounded-full bg-zinc-950/10 dark:bg-white/10"
        >
            <div className="h-full bg-zinc-900 dark:bg-white" style={{ width: `${percentage}%` }} />
        </div>
    );
}

type RolloutFormProps = { url: string; number: number; percentage: number; hashAttribute: string };

/** A rollout's percentage, saved on its own so widening a rollout never opens the rule form. */
function RolloutForm({ url, number, percentage, hashAttribute }: RolloutFormProps) {
    const saved = String(percentage);
    // Null until it differs from what's saved, so a discarded draft doesn't leave its percentage here.
    const [typed, setTyped] = useState<string | null>(null);
    const text = typed ?? saved;

    return (
        // Enter in an unchanged field would open a draft that changes nothing.
        <Form
            action={url}
            method="put"
            options={{ preserveScroll: true, preserveState: true }}
            onBefore={() => typed !== null}
            onSuccess={() => setTyped(null)}
        >
            {({ errors, processing }) => (
                <Field>
                    <div data-slot="control" className="flex flex-wrap items-center gap-x-3 gap-y-2">
                        <RolloutBar percentage={percentageOf(text) ?? percentage} />
                        <PercentageInput
                            value={text}
                            onChange={(changed) => setTyped(changed === saved ? null : changed)}
                            aria-label={`Percentage for rule ${number}`}
                            invalid={typed !== null && Boolean(errors.rollout_percentage)}
                        />
                        <span>
                            of users by <Code>{hashAttribute}</Code>
                        </span>
                        {typed !== null && (
                            <Button
                                type="submit"
                                outline
                                disabled={processing}
                                aria-label={`Save to draft, percentage for rule ${number}`}
                            >
                                Save to draft
                            </Button>
                        )}
                    </div>
                    {typed !== null && errors.rollout_percentage && (
                        <ErrorMessage>{errors.rollout_percentage}</ErrorMessage>
                    )}
                </Field>
            )}
        </Form>
    );
}

/** A rule keeps working on an attribute outside the schema; this says which ones it names. */
function StrayAttributes({ keys }: { keys: string[] }) {
    return keys.map((key) => (
        <p
            key={key}
            className="mt-2 flex items-start gap-1.5 text-base/6 text-amber-700 sm:text-sm/6 dark:text-amber-400"
        >
            <ExclamationTriangleIcon aria-hidden="true" className="mt-1 size-4 shrink-0 sm:mt-0.5" />
            <span>
                <Code>{key}</Code> isn't in the attribute schema.
            </span>
        </p>
    ));
}

type RuleCardProps = {
    flag: Flag;
    rule: TargetingRule;
    /** Its place in the list, from 1. */
    number: number;
    last: boolean;
    /** Its environment's key. */
    environment: string;
    /** How it differs from the live revision, on a draft. */
    mark: RuleMark | null;
    draft: OpenDraft | null;
    canChange: boolean;
    groups: GroupSummary[];
    attributes: Attribute[];
};

export function RuleCard({
    flag,
    rule,
    number,
    last,
    environment,
    mark,
    draft,
    canChange,
    groups,
    attributes,
}: RuleCardProps) {
    const [editing, setEditing] = useState(false);
    const url = `/flags/${flag.key}/environments/${environment}/rules/${rule.id}`;
    const move = (direction: 'up' | 'down') => router.put(`${url}/position`, { direction }, { preserveScroll: true });

    return (
        <li className="rounded-lg bg-zinc-50 px-4 pt-3.5 pb-4 ring-1 ring-zinc-950/10 ring-inset dark:bg-zinc-900 dark:ring-white/10">
            {/* On a phone the title goes under the number and the buttons, which leave it no room. */}
            <div className="flex flex-wrap items-start gap-x-2.5 gap-y-1 sm:flex-nowrap">
                <span className="flex size-6 shrink-0 items-center justify-center rounded-full bg-zinc-950/7.5 text-sm/6 font-semibold text-zinc-950 tabular-nums dark:bg-white/10 dark:text-white">
                    {number}
                </span>
                <Subheading
                    level={3}
                    className="order-last basis-full wrap-anywhere sm:order-none sm:min-w-0 sm:flex-1 sm:leading-6!"
                >
                    {ruleTitle(rule)} {mark && <Badge color="amber">{mark}</Badge>}
                </Subheading>
                {canChange && (
                    <div className="-my-1.5 -mr-2 ml-auto flex shrink-0">
                        <Button
                            plain
                            disabled={number === 1}
                            aria-label={`Move rule ${number} up`}
                            onClick={() => move('up')}
                        >
                            <ArrowUpIcon />
                        </Button>
                        <Button
                            plain
                            disabled={last}
                            aria-label={`Move rule ${number} down`}
                            onClick={() => move('down')}
                        >
                            <ArrowDownIcon />
                        </Button>
                        <Button plain aria-label={`Edit rule ${number}`} onClick={() => setEditing(true)}>
                            Edit
                        </Button>
                        <RuleDialog
                            open={editing}
                            onClose={() => setEditing(false)}
                            flag={flag}
                            environment={environment}
                            draft={draft}
                            groups={groups}
                            attributes={attributes}
                            editing={{ rule, number }}
                        />
                    </div>
                )}
            </div>
            <dl className="mt-3 grid grid-cols-[2.75rem_minmax(0,1fr)] items-baseline gap-x-3 gap-y-2 text-base/6 wrap-anywhere text-zinc-950 sm:text-sm/6 dark:text-white [&>dt]:text-zinc-500 dark:[&>dt]:text-zinc-400">
                {rule.conditions.length === 0 && (
                    <>
                        <dt>If</dt>
                        <dd>anyone</dd>
                    </>
                )}
                {rule.conditions.map((condition, index) => (
                    <Fragment key={index}>
                        <dt>{index === 0 ? 'If' : 'And'}</dt>
                        <dd>
                            <Parts parts={describeCondition(condition, groups, VALUES_SHOWN)} />
                        </dd>
                    </Fragment>
                ))}
                <dt>Serve</dt>
                <dd>
                    <FlagValue type={flag.value_type} value={rule.value} />
                </dd>
                {rule.rollout_percentage !== null && (
                    <>
                        <dt>To</dt>
                        <dd>
                            {canChange ? (
                                <RolloutForm
                                    url={`${url}/rollout`}
                                    number={number}
                                    percentage={rule.rollout_percentage}
                                    hashAttribute={rule.hash_attribute}
                                />
                            ) : (
                                <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
                                    <RolloutBar percentage={rule.rollout_percentage} />
                                    <span>
                                        <Parts parts={describeRollout(rule.rollout_percentage, rule.hash_attribute)} />
                                    </span>
                                </div>
                            )}
                        </dd>
                    </>
                )}
            </dl>
            <StrayAttributes keys={strayAttributes(rule, attributes)} />
        </li>
    );
}
