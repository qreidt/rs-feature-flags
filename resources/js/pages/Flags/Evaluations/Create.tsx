import { Form, Head, usePage } from '@inertiajs/react';
import { TableCard } from '@/components/card';
import { Button } from '@/components/catalyst/button';
import { Subheading } from '@/components/catalyst/heading';
import { TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/catalyst/table';
import { Text } from '@/components/catalyst/text';
import { ServedValue } from '@/components/rule-sentence';
import { TestAttributesInput } from '@/components/test-attributes-input';
import AppLayout from '@/layouts/app-layout';
import FlagLayout from '@/layouts/flag-layout';
import { crumbs, flagCrumb } from '@/lib/crumbs';
import { describeReason } from '@/lib/targeting-rules';
import type { Attribute, Environment, Evaluation, Flag, FlagHeader, FlagRevision } from '@/types';

type ResultsProps = { evaluations: Evaluation[]; revision: FlagRevision; environments: Environment[] };

function Results({ evaluations, revision, environments }: ResultsProps) {
    const keys = new Map(environments.map((environment) => [environment.id, environment.key]));
    const rows = new Map(revision.flag_environments?.map((row) => [row.environment_id, row]));

    return (
        <TableCard className="mt-8">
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
                            {describeReason(evaluation, rows.get(evaluation.environment_id)?.targeting_rules ?? [])}
                        </TableCell>
                    </TableRow>
                ))}
            </TableBody>
        </TableCard>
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
    const which = header.draft && (header.viewing_live ? 'the live revision' : 'the draft');

    return (
        <>
            <Head title={`Test · ${flag.key}`} />
            <section className="mt-8 max-w-2xl">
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
                {/* Flashed for one visit, so they go when the picker changes the revision. */}
                {evaluations && evaluations.length > 0 && (
                    <Results evaluations={evaluations} revision={revision} environments={environments} />
                )}
            </section>
        </>
    );
}

Create.layout = ({ flag, header }: CreateProps) => [
    [AppLayout, crumbs(flagCrumb(flag), { name: 'Test' })],
    [FlagLayout, { flag, header, tab: 'test' }],
];
