import { Form, Head, usePage } from '@inertiajs/react';
import { Card } from '@/components/card';
import { Button } from '@/components/catalyst/button';
import { Subheading } from '@/components/catalyst/heading';
import { Text, TextLink } from '@/components/catalyst/text';
import { ServedValue } from '@/components/rule-sentence';
import { TestAttributesInput } from '@/components/test-attributes-input';
import AppLayout from '@/layouts/app-layout';
import FlagLayout from '@/layouts/flag-layout';
import { crumbs, flagCrumb } from '@/lib/crumbs';
import { describeReason } from '@/lib/targeting-rules';
import type { Attribute, Environment, Evaluation, Flag, FlagHeader, FlagRevision, TargetingRule } from '@/types';

type ResultProps = { evaluation: Evaluation; environment?: Environment; rules: TargetingRule[] };

/** What one environment serves this user, and why. */
function Result({ evaluation, environment, rules }: ResultProps) {
    const description = rules.find((rule) => rule.origin_id === evaluation.rule_id)?.description;

    return (
        <li className="py-3">
            <div className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1 text-base/6 sm:text-sm/6">
                <span className="font-mono font-medium text-zinc-950 dark:text-white">{environment?.key}</span>
                {evaluation.reason === 'off' ? (
                    <span className="text-zinc-500 dark:text-zinc-400">No value</span>
                ) : (
                    <ServedValue value={evaluation.value} />
                )}
            </div>
            <Text className="wrap-anywhere">
                {describeReason(evaluation, rules)}
                {description && ` · ${description}`}
            </Text>
        </li>
    );
}

type ResultsProps = {
    /** Flashed for one visit, so they go when the picker changes the revision. */
    evaluations?: Evaluation[];
    header: FlagHeader;
    revision: FlagRevision;
    environments: Environment[];
};

function Results({ evaluations, header, revision, environments }: ResultsProps) {
    const byId = new Map(environments.map((environment) => [environment.id, environment]));
    const rows = new Map(revision.flag_environments?.map((row) => [row.environment_id, row]));
    const which = header.draft && !header.viewing_live ? 'the draft' : 'live now';

    return (
        <Card className="self-start">
            <div className="py-4">
                <Subheading>What this user gets</Subheading>
                <Text className="mt-1">
                    From revision {revision.number}, {which}.
                </Text>
            </div>
            {/* Announced, as the button that fills it is in the other card. */}
            <div aria-live="polite" className="border-t border-zinc-950/5 dark:border-white/5">
                {environments.length === 0 ? (
                    <Text className="py-4">
                        There are no environments yet. <TextLink href="/environments">Go to Environments</TextLink>
                    </Text>
                ) : evaluations ? (
                    <ul className="divide-y divide-zinc-950/5 dark:divide-white/5">
                        {evaluations.map((evaluation) => (
                            <Result
                                key={evaluation.environment_id}
                                evaluation={evaluation}
                                environment={byId.get(evaluation.environment_id)}
                                rules={rows.get(evaluation.environment_id)?.targeting_rules ?? []}
                            />
                        ))}
                    </ul>
                ) : (
                    <Text className="py-4">Choose Evaluate to see each environment's value.</Text>
                )}
            </div>
        </Card>
    );
}

type CreateProps = {
    flag: Flag;
    header: FlagHeader;
    /** The revision the attributes run against, with its rows and their rules in order. */
    revision: FlagRevision;
    environments: Environment[];
    /** The attribute schema. With one, the attributes are typed fields; without, a JSON textarea. */
    attributes: Attribute[];
};

export default function Create({ flag, header, revision, environments, attributes }: CreateProps) {
    const { evaluations } = usePage().flash;

    return (
        <>
            <Head title={`Test · ${flag.key}`} />
            <div className="mt-8 grid gap-6 xl:grid-cols-2">
                <Card className="self-start py-4">
                    <Subheading>Test attributes</Subheading>
                    <Text className="mt-1">
                        {attributes.length > 0
                            ? "Fill in a user's attributes to see what each environment serves them, and why. Empty fields are left out."
                            : "Type a user's attributes as a JSON object to see what each environment serves them, and why."}{' '}
                        Nothing is saved.
                    </Text>
                    {/* Kept state keeps what the input holds through the redirect back here. */}
                    <Form
                        action={`/flags/${flag.key}/evaluations`}
                        method="post"
                        options={{ preserveScroll: true, preserveState: true }}
                        className="mt-4"
                    >
                        {({ errors, processing, clearErrors }) => (
                            <>
                                <input type="hidden" name="revision" value={revision.number} />
                                <TestAttributesInput
                                    attributes={attributes}
                                    error={errors.attributes}
                                    onModeChange={() => clearErrors('attributes')}
                                />
                                <Button type="submit" className="mt-6" disabled={processing}>
                                    Evaluate
                                </Button>
                            </>
                        )}
                    </Form>
                </Card>
                <Results evaluations={evaluations} header={header} revision={revision} environments={environments} />
            </div>
        </>
    );
}

Create.layout = ({ flag, header }: CreateProps) => [
    [AppLayout, crumbs(flagCrumb(flag), { name: 'Test' })],
    [FlagLayout, { flag, header, tab: 'test' }],
];
