import clsx from 'clsx';
import { Badge } from '@/components/catalyst/badge';
import { Subheading } from '@/components/catalyst/heading';
import { Text } from '@/components/catalyst/text';
import { RuleSentence, ServedValue } from '@/components/rule-sentence';
import { changesByEnvironment, defaultValueChange, rolloutText } from '@/lib/revision-changes';
import type { Change, Environment } from '@/types';

function OnOff({ enabled }: { enabled: boolean }) {
    return <>{enabled ? 'On' : 'Off'}</>;
}

/** Struck through: what apps get today. */
function Before({ children }: { children: React.ReactNode }) {
    return <del className="text-red-700 dark:text-red-400">{children}</del>;
}

/** What apps get once this is published. */
function After({ children }: { children: React.ReactNode }) {
    return <ins className="font-semibold text-green-700 no-underline dark:text-green-400">{children}</ins>;
}

type EnvironmentChange = Exclude<Change, { kind: 'default_value' }>;

function ChangeSentence({ change }: { change: EnvironmentChange }) {
    switch (change.kind) {
        case 'switch':
            return (
                <>
                    Switch:{' '}
                    <Before>
                        <OnOff enabled={change.from} />
                    </Before>{' '}
                    →{' '}
                    <After>
                        <OnOff enabled={change.to} />
                    </After>
                </>
            );
        case 'rule_added':
            return (
                <>
                    Rule {change.number} added: <RuleSentence {...change.rule} />
                </>
            );
        case 'rule_removed':
            return (
                <>
                    Rule {change.number} removed: <RuleSentence {...change.rule} />
                </>
            );
        case 'rule_edited':
            return (
                <>
                    Rule {change.number} edited.
                    <span className="mt-1 block">
                        Was: <RuleSentence {...change.from} />
                    </span>
                    <span className="mt-1 block">
                        Now: <RuleSentence {...change.to} />
                    </span>
                </>
            );
        case 'rollout':
            return (
                <>
                    Rule {change.number} rolls out to <Before>{rolloutText(change.from)}</Before> →{' '}
                    <After>{rolloutText(change.to)}</After>
                </>
            );
        case 'rule_moved':
            return (
                <>
                    Rule {change.from} moved to {change.to}: <RuleSentence {...change.rule} />
                </>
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

function EnvironmentChanges({ environment, changes }: { environment: Environment; changes: EnvironmentChange[] }) {
    return (
        <li className="py-5">
            <p className="font-mono text-base/6 font-medium text-zinc-950 sm:text-sm/6 dark:text-white">
                {environment.key}
                {environment.protected && <Badge className="ml-2 font-sans">Protected</Badge>}
            </p>
            {changes.length === 0 ? (
                <Text>Unchanged</Text>
            ) : (
                <ul className="mt-3 space-y-2">
                    {changes.map((change, index) => (
                        <li
                            key={index}
                            className={clsx(
                                'rounded-r-lg border-l-[3px] bg-zinc-50 px-3 py-2 text-base/6 text-zinc-950 sm:text-sm/6 dark:bg-white/5 dark:text-white',
                                border[change.kind],
                            )}
                        >
                            <ChangeSentence change={change} />
                        </li>
                    ))}
                </ul>
            )}
        </li>
    );
}

type RevisionChangesProps = {
    changes: Change[];
    environments: Environment[];
    /** The revision's own, shown when it changed nothing about it. */
    defaultValue: unknown;
};

/** What a revision changes against the one before it, by environment. */
export function RevisionChanges({ changes, environments, defaultValue }: RevisionChangesProps) {
    const byEnvironment = changesByEnvironment(changes);
    const changed = defaultValueChange(changes);

    return (
        <>
            <section className="mt-10 max-w-2xl">
                <Subheading>Default value</Subheading>
                <Text>
                    {changed ? (
                        <>
                            <Before>
                                <ServedValue value={changed.from} />
                            </Before>{' '}
                            →{' '}
                            <After>
                                <ServedValue value={changed.to} />
                            </After>
                        </>
                    ) : (
                        <>
                            Unchanged, <ServedValue value={defaultValue} />
                        </>
                    )}
                </Text>
            </section>
            <section className="mt-10 max-w-2xl">
                <Subheading>Environments</Subheading>
                <ul className="mt-2 divide-y divide-zinc-950/5 border-t border-zinc-950/5 dark:divide-white/5 dark:border-white/5">
                    {environments.map((environment) => (
                        <EnvironmentChanges
                            key={environment.id}
                            environment={environment}
                            changes={byEnvironment.get(environment.id) ?? []}
                        />
                    ))}
                </ul>
            </section>
        </>
    );
}
