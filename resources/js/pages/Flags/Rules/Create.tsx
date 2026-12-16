import { Head } from '@inertiajs/react';
import { Heading } from '@/components/catalyst/heading';
import { Code, Text } from '@/components/catalyst/text';
import { TargetingRuleForm } from '@/components/targeting-rule-form';
import AppLayout from '@/layouts/app-layout';
import { crumbs, flagCrumb } from '@/lib/crumbs';
import type { Attribute, Environment, Flag, GroupSummary } from '@/types';

export default function Create({
    flag,
    environment,
    saved_groups,
    attributes,
}: {
    flag: Flag;
    environment: Environment;
    saved_groups: GroupSummary[];
    attributes: Attribute[];
}) {
    const flagPage = `/flags/${flag.key}`;

    return (
        <>
            <Head title={`Add rule · ${flag.key}`} />
            <Heading>Add rule</Heading>
            <Text className="mt-2">
                For <Code>{flag.key}</Code> in <Code>{environment.key}</Code>. New rules run after the ones already
                there. Adding one changes the flag's draft: apps see it once the draft is published.
            </Text>
            <TargetingRuleForm
                flag={flag}
                action={`/flags/${flag.key}/environments/${environment.key}/rules`}
                method="post"
                submitLabel="Add rule"
                cancelHref={flagPage}
                groups={saved_groups}
                attributes={attributes}
            />
        </>
    );
}

Create.layout = ({ flag }: { flag: Flag }) => [AppLayout, crumbs(flagCrumb(flag), { name: 'Add rule' })];
