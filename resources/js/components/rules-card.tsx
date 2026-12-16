import { PlusIcon } from '@heroicons/react/16/solid';
import { useState } from 'react';
import { Card } from '@/components/card';
import { Button } from '@/components/catalyst/button';
import { Subheading } from '@/components/catalyst/heading';
import { Text } from '@/components/catalyst/text';
import { DefaultValueControl } from '@/components/default-value-control';
import { FlagValue } from '@/components/flag-value';
import { RuleCard } from '@/components/rule-card';
import { RuleDialog } from '@/components/rule-dialog';
import { TabPanel, TabPanels, Tabs } from '@/components/tabs';
import { ruleMark } from '@/lib/rule-marks';
import type { Attribute, Environment, Flag, FlagEnvironment, GroupSummary, OpenDraft } from '@/types';

/** What users no rule matches get, and the only value of a flag with no rules. */
function DefaultValue({
    flag,
    value,
    hasRules,
    canChange,
}: {
    flag: Flag;
    value: unknown;
    hasRules: boolean;
    canChange: boolean;
}) {
    return (
        <div className="mt-3 flex flex-wrap items-center justify-between gap-x-4 gap-y-2 rounded-lg border border-dashed border-zinc-950/20 px-4 py-3 dark:border-white/20">
            <div>
                <Subheading level={3}>
                    {hasRules ? 'Everyone else gets the default value' : 'No rules. Everyone gets the default value'}
                </Subheading>
                <Text>It's the same in every environment.</Text>
            </div>
            <div className="min-w-0">
                {canChange ? (
                    <DefaultValueControl flag={flag} value={value} />
                ) : (
                    <FlagValue type={flag.value_type} value={value} />
                )}
            </div>
        </div>
    );
}

type RulesCardProps = {
    flag: Flag;
    environments: Environment[];
    /** The shown revision's rows, by environment id, with their rules in order. */
    rows: Map<number, FlagEnvironment>;
    /** The live revision's rows when a draft is shown, to mark what the draft adds and edits. */
    liveRows: Map<number, FlagEnvironment> | null;
    /** The shown revision's. */
    defaultValue: unknown;
    draft: OpenDraft | null;
    canChange: boolean;
    groups: GroupSummary[];
    attributes: Attribute[];
};

export function RulesCard({
    flag,
    environments,
    rows,
    liveRows,
    defaultValue,
    draft,
    canChange,
    groups,
    attributes,
}: RulesCardProps) {
    const [selected, setSelected] = useState(
        () => (environments.find((environment) => environment.protected) ?? environments[0])?.key,
    );
    const [adding, setAdding] = useState(false);
    const rulesIn = (environment: Environment) => rows.get(environment.id)?.targeting_rules ?? [];

    return (
        <Card className="mt-6 py-5">
            <div className="flex flex-wrap items-start justify-between gap-x-4 gap-y-3">
                <div>
                    <Subheading>Rules</Subheading>
                    <Text>Rules run in order. The first that matches serves its value.</Text>
                </div>
                {canChange && selected && (
                    <>
                        <Button outline onClick={() => setAdding(true)}>
                            <PlusIcon />
                            Add rule
                        </Button>
                        <RuleDialog
                            open={adding}
                            onClose={() => setAdding(false)}
                            flag={flag}
                            environment={selected}
                            draft={draft}
                            groups={groups}
                            attributes={attributes}
                        />
                    </>
                )}
            </div>
            {environments.length === 0 ? (
                <DefaultValue flag={flag} value={defaultValue} hasRules={false} canChange={canChange} />
            ) : (
                <Tabs
                    label="Environment"
                    mono
                    className="mt-2"
                    tabs={environments.map((environment) => ({
                        value: environment.key,
                        name: environment.key,
                        count: rulesIn(environment).length,
                    }))}
                    selected={selected}
                    onChange={setSelected}
                >
                    <TabPanels>
                        {environments.map((environment) => {
                            const rules = rulesIn(environment);
                            const liveRules = liveRows?.get(environment.id)?.targeting_rules ?? [];

                            return (
                                <TabPanel key={environment.id} className="pt-4 -outline-offset-2">
                                    {!rows.get(environment.id)?.enabled && (
                                        <Text className="mb-4 rounded-lg bg-zinc-950/5 px-4 py-2.5 dark:bg-white/5">
                                            Off. Apps get no value here, whatever the rules say.
                                        </Text>
                                    )}
                                    {rules.length > 0 && (
                                        <ol className="space-y-3">
                                            {rules.map((rule, index) => (
                                                // A draft's copy of a rule has its own id, and the card outlives that.
                                                <RuleCard
                                                    key={rule.origin_id}
                                                    flag={flag}
                                                    rule={rule}
                                                    number={index + 1}
                                                    last={index === rules.length - 1}
                                                    environment={environment.key}
                                                    mark={liveRows && ruleMark(rule, liveRules)}
                                                    draft={draft}
                                                    canChange={canChange}
                                                    groups={groups}
                                                    attributes={attributes}
                                                />
                                            ))}
                                        </ol>
                                    )}
                                    <DefaultValue
                                        flag={flag}
                                        value={defaultValue}
                                        hasRules={rules.length > 0}
                                        canChange={canChange}
                                    />
                                </TabPanel>
                            );
                        })}
                    </TabPanels>
                </Tabs>
            )}
        </Card>
    );
}
