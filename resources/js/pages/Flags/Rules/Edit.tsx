import { Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { Button } from '@/components/catalyst/button';
import { Dialog, DialogActions, DialogDescription, DialogTitle } from '@/components/catalyst/dialog';
import { Heading } from '@/components/catalyst/heading';
import { Code, Text } from '@/components/catalyst/text';
import { TargetingRuleForm } from '@/components/targeting-rule-form';
import AppLayout from '@/layouts/app-layout';
import { crumbs, flagCrumb } from '@/lib/crumbs';
import type { Attribute, Environment, Flag, GroupSummary, TargetingRule } from '@/types';

function DeleteRule({ href }: { href: string }) {
    const [open, setOpen] = useState(false);
    const [deleting, setDeleting] = useState(false);

    const destroy = () =>
        router.delete(href, {
            onStart: () => setDeleting(true),
            onFinish: () => setDeleting(false),
        });

    return (
        <>
            <Button outline onClick={() => setOpen(true)}>
                Delete
            </Button>
            <Dialog open={open} onClose={setOpen}>
                <DialogTitle>Delete this rule?</DialogTitle>
                <DialogDescription>
                    It leaves the flag's draft. Once the draft is published, users it matches fall through to the next
                    rule, or to the default value.
                </DialogDescription>
                <DialogActions>
                    <Button plain onClick={() => setOpen(false)}>
                        Cancel
                    </Button>
                    <Button color="red" disabled={deleting} onClick={destroy}>
                        Delete rule
                    </Button>
                </DialogActions>
            </Dialog>
        </>
    );
}

export default function Edit({
    flag,
    environment,
    rule,
    saved_groups,
    attributes,
}: {
    flag: Flag;
    environment: Environment;
    rule: TargetingRule;
    saved_groups: GroupSummary[];
    attributes: Attribute[];
}) {
    const flagPage = `/flags/${flag.key}`;
    const href = `${flagPage}/environments/${environment.key}/rules/${rule.id}`;

    return (
        <>
            <Head title={`Edit rule · ${flag.key}`} />
            <div className="flex flex-wrap items-center justify-between gap-4">
                <Heading>Edit rule</Heading>
                <DeleteRule href={href} />
            </div>
            <Text className="mt-2">
                For <Code>{flag.key}</Code> in <Code>{environment.key}</Code>. Saving keeps its place in the order and
                changes the flag's draft.
            </Text>
            <TargetingRuleForm
                flag={flag}
                action={href}
                method="put"
                submitLabel="Save changes"
                cancelHref={flagPage}
                groups={saved_groups}
                attributes={attributes}
                rule={rule}
            />
        </>
    );
}

Edit.layout = ({ flag }: { flag: Flag }) => [AppLayout, crumbs(flagCrumb(flag), { name: 'Edit rule' })];
