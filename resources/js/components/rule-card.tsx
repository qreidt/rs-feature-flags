import { ArrowDownIcon, ArrowUpIcon, ExclamationTriangleIcon } from '@heroicons/react/16/solid';
import { Form, router } from '@inertiajs/react';
import { Button } from '@/components/catalyst/button';
import { ErrorMessage, Field } from '@/components/catalyst/fieldset';
import { Input, InputGroup } from '@/components/catalyst/input';
import { Code, Text } from '@/components/catalyst/text';
import { RuleSentence, sentenceOf } from '@/components/rule-sentence';
import { strayAttributes } from '@/lib/attributes';
import type { Attribute, GroupSummary, TargetingRule } from '@/types';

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

type RuleCardProps = {
    rule: TargetingRule;
    /** Its place in the list, from 1. */
    number: number;
    last: boolean;
    /** The rules of its environment, such as `/flags/checkout/environments/production/rules`. */
    rulesUrl: string;
    canChange: boolean;
    groups: GroupSummary[];
    attributes: Attribute[];
};

export function RuleCard({ rule, number, last, rulesUrl, canChange, groups, attributes }: RuleCardProps) {
    const url = `${rulesUrl}/${rule.id}`;
    const move = (direction: 'up' | 'down') => router.put(`${url}/position`, { direction }, { preserveScroll: true });

    return (
        <li className="flex gap-3">
            <span className="text-base/6 text-zinc-500 tabular-nums sm:text-sm/6 dark:text-zinc-400">{number}.</span>
            <div className="min-w-0 flex-1">
                <p className="text-base/6 text-zinc-950 sm:text-sm/6 dark:text-white">
                    <RuleSentence {...sentenceOf(rule)} groups={groups} />
                </p>
                <StrayAttributes keys={strayAttributes(rule, attributes)} />
                {rule.description && <Text>{rule.description}</Text>}
                {canChange && rule.rollout_percentage !== null && (
                    <RolloutControl url={`${url}/rollout`} percentage={rule.rollout_percentage} number={number} />
                )}
            </div>
            {canChange && (
                <div className="-my-1.5 flex shrink-0">
                    <Button
                        plain
                        disabled={number === 1}
                        aria-label={`Move rule ${number} up`}
                        onClick={() => move('up')}
                    >
                        <ArrowUpIcon />
                    </Button>
                    <Button plain disabled={last} aria-label={`Move rule ${number} down`} onClick={() => move('down')}>
                        <ArrowDownIcon />
                    </Button>
                    <Button plain href={`${url}/edit`} aria-label={`Edit rule ${number}`}>
                        Edit
                    </Button>
                </div>
            )}
        </li>
    );
}
