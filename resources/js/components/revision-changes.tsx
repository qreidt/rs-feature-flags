import { ArrowRightIcon } from '@heroicons/react/16/solid';
import clsx from 'clsx';
import type { ReactNode } from 'react';
import { Card } from '@/components/card';
import { Badge } from '@/components/catalyst/badge';
import { Subheading } from '@/components/catalyst/heading';
import { Text } from '@/components/catalyst/text';
import { After, Before, Parts, ServedValue } from '@/components/rule-sentence';
import {
    changeCount,
    changesByEnvironment,
    defaultValueChange,
    describeRule,
    keyList,
    rolloutNote,
    rolloutText,
} from '@/lib/revision-changes';
import { ruleTitle } from '@/lib/targeting-rules';
import type { Change, Environment, GroupSummary, Rollout, RuleState } from '@/types';

/** How many values of a list a rule that only moved shows. */
const VALUES_SHOWN = 4;

function Swap({ from, to }: { from: ReactNode; to: ReactNode }) {
    return (
        <div className="mt-1 flex flex-wrap items-center gap-x-2 gap-y-1">
            <Before>{from}</Before>
            <ArrowRightIcon role="img" aria-label="to" className="size-4 shrink-0 fill-zinc-500 dark:fill-zinc-400" />
            <After>{to}</After>
        </div>
    );
}

/** Both percentages on one bar: what stays, then what comes in green or goes in red. */
function RolloutChange({ from, to }: { from: Rollout | null; to: Rollout | null }) {
    const [was, now] = [from?.percentage ?? 100, to?.percentage ?? 100];

    return (
        <>
            <Swap from={rolloutText(from)} to={rolloutText(to)} />
            <div
                aria-hidden="true"
                className="mt-3 flex h-2 overflow-hidden rounded-full bg-zinc-950/10 dark:bg-white/10"
            >
                <div className="bg-zinc-900 dark:bg-white" style={{ width: `${Math.min(was, now)}%` }} />
                <div
                    className={now > was ? 'bg-green-600 dark:bg-green-500' : 'bg-red-600 dark:bg-red-500'}
                    style={{ width: `${Math.abs(now - was)}%` }}
                />
            </div>
            <Text className="mt-2">{rolloutNote(from, to)}</Text>
        </>
    );
}

/** Was and Now, with what differs colored. A rule's sentence leaves its description out, so that's on its own. */
function RuleEdit({ from, to, groups }: { from: RuleState; to: RuleState; groups: GroupSummary[] }) {
    const decides = ({ conditions, value }: RuleState) => JSON.stringify([conditions, value]);

    return (
        <>
            {from.description !== to.description && (
                <Swap from={from.description ?? 'No description'} to={to.description ?? 'No description'} />
            )}
            {decides(from) !== decides(to) && (
                <dl className="mt-1 grid grid-cols-[2.5rem_minmax(0,1fr)] gap-y-1 [&>dt]:text-zinc-500 dark:[&>dt]:text-zinc-400">
                    <dt>Was</dt>
                    <dd>
                        <Parts parts={describeRule(from, groups, { against: to })} changed={Before} />
                    </dd>
                    <dt>Now</dt>
                    <dd>
                        <Parts parts={describeRule(to, groups, { against: from })} changed={After} />
                    </dd>
                </dl>
            )}
        </>
    );
}

type EnvironmentChange = Exclude<Change, { kind: 'default_value' }>;

function titleOf(change: EnvironmentChange): string {
    switch (change.kind) {
        case 'switch':
            return 'Switch';
        case 'rule_added':
            return `Rule ${change.number} added · ${ruleTitle(change.rule)}`;
        case 'rule_removed':
            return `Rule ${change.number} removed · ${ruleTitle(change.rule)}`;
        case 'rule_edited':
            return `Rule ${change.number} edited · ${ruleTitle(change.to)}`;
        case 'rollout':
            return `Rule ${change.number} rollout · ${ruleTitle(change.rule)}`;
        case 'rule_moved':
            return `Rule ${change.from} moved to ${change.to} · ${ruleTitle(change.rule)}`;
    }
}

function ChangeBody({ change, groups }: { change: EnvironmentChange; groups: GroupSummary[] }) {
    switch (change.kind) {
        case 'switch':
            return <Swap from={change.from ? 'On' : 'Off'} to={change.to ? 'On' : 'Off'} />;
        case 'rule_added':
        case 'rule_removed':
            // Every value is new or gone, so none is cut.
            return (
                <p className="mt-1">
                    <Parts parts={describeRule(change.rule, groups)} />
                </p>
            );
        case 'rule_edited':
            return <RuleEdit from={change.from} to={change.to} groups={groups} />;
        case 'rollout':
            return <RolloutChange from={change.from} to={change.to} />;
        case 'rule_moved':
            return (
                <p className="mt-1">
                    <Parts parts={describeRule(change.rule, groups, { limit: VALUES_SHOWN })} />
                </p>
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

function ChangeCard({ title, color, children }: { title: string; color: string; children: ReactNode }) {
    return (
        <li
            className={clsx(
                'rounded-r-lg border-l-[3px] bg-zinc-50 px-3.5 py-3 text-base/6 wrap-anywhere text-zinc-950 sm:text-sm/6 dark:bg-white/5 dark:text-white',
                color,
            )}
        >
            <p className="font-medium">{title}</p>
            {children}
        </li>
    );
}

function Group({ title, children }: { title: ReactNode; children: ReactNode }) {
    return (
        <section className="border-t border-zinc-950/5 py-4 dark:border-white/5">
            <Subheading level={3}>{title}</Subheading>
            <ul className="mt-3 space-y-3">{children}</ul>
        </section>
    );
}

type RevisionChangesProps = {
    title: string;
    /** What it's compared with. */
    comparedWith: string;
    changes: Change[];
    environments: Environment[];
    groups: GroupSummary[];
    className?: string;
};

/** What a revision changes against the one before it, by environment. */
export function RevisionChanges({
    title,
    comparedWith,
    changes,
    environments,
    groups,
    className,
}: RevisionChangesProps) {
    const byEnvironment = changesByEnvironment(changes);
    const defaultValue = defaultValueChange(changes);
    const changed = environments.filter(({ id }) => byEnvironment.has(id));
    const unchanged = environments.filter(({ id }) => !byEnvironment.has(id)).map(({ key }) => key);

    return (
        <Card className={className}>
            <div className="py-4">
                <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
                    <Subheading>{title}</Subheading>
                    <Badge color={changes.length > 0 ? 'amber' : 'zinc'}>{changeCount(changes.length)}</Badge>
                </div>
                <Text className="mt-1">{comparedWith}</Text>
            </div>
            {defaultValue && (
                <Group title="Every environment">
                    <ChangeCard title="Default value" color="border-amber-500">
                        <Swap
                            from={<ServedValue value={defaultValue.from} />}
                            to={<ServedValue value={defaultValue.to} />}
                        />
                    </ChangeCard>
                </Group>
            )}
            {changed.map((environment) => (
                <Group
                    key={environment.id}
                    title={
                        <>
                            <span className="font-mono">{environment.key}</span>
                            {environment.protected && <Badge className="ml-2">Protected</Badge>}
                        </>
                    }
                >
                    {byEnvironment.get(environment.id)?.map((change, index) => (
                        <ChangeCard key={index} title={titleOf(change)} color={border[change.kind]}>
                            <ChangeBody change={change} groups={groups} />
                        </ChangeCard>
                    ))}
                </Group>
            ))}
            {unchanged.length > 0 && (
                <Text className="border-t border-zinc-950/5 py-4 dark:border-white/5">
                    Switches and rules stay the same in {keyList(unchanged)}.
                </Text>
            )}
        </Card>
    );
}
