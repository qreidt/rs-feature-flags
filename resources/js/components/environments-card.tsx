import { router } from '@inertiajs/react';
import { Card } from '@/components/card';
import { Badge } from '@/components/catalyst/badge';
import { Description, Label } from '@/components/catalyst/fieldset';
import { Subheading } from '@/components/catalyst/heading';
import { Switch, SwitchField } from '@/components/catalyst/switch';
import { Text, TextLink } from '@/components/catalyst/text';
import type { Environment, Flag, FlagEnvironment } from '@/types';

/** Admins publish changes to a protected environment. */
function ProtectedBadge({ environment }: { environment: Environment }) {
    return environment.protected ? <Badge className="ml-2 font-sans">Protected</Badge> : null;
}

/** What someone who can't change an environment sees in place of the switch: the state, with nothing to press. */
function EnvironmentState({ environment, enabled }: { environment: Environment; enabled: boolean }) {
    return (
        <>
            <div className="flex items-start justify-between gap-4">
                <span className="font-mono text-base/6 font-medium text-zinc-950 sm:text-sm/6 dark:text-white">
                    {environment.key}
                    <ProtectedBadge environment={environment} />
                </span>
                <Badge color={enabled ? 'green' : 'zinc'}>{enabled ? 'On' : 'Off'}</Badge>
            </div>
            {environment.description && <Text>{environment.description}</Text>}
        </>
    );
}

type EnvironmentsCardProps = {
    flag: Flag;
    environments: Environment[];
    /** The shown revision's rows, by environment id. No row means off. */
    rows: Map<number, FlagEnvironment>;
    canChange: boolean;
};

export function EnvironmentsCard({ flag, environments, rows, canChange }: EnvironmentsCardProps) {
    const isOn = (environment: Environment) => rows.get(environment.id)?.enabled ?? false;
    const toggle = (environment: Environment, enabled: boolean) =>
        router.put(`/flags/${flag.key}/environments/${environment.key}`, { enabled }, { preserveScroll: true });

    return (
        <Card className="mt-6 py-5">
            <Subheading>Environments</Subheading>
            <Text>Where this flag is off, apps get no value for it and fall back to their own default.</Text>
            {environments.length === 0 ? (
                <Text className="mt-4">
                    No environments yet. <TextLink href="/environments">Create one</TextLink> to turn this flag on
                    somewhere.
                </Text>
            ) : (
                <ul className="mt-4 grid grid-cols-[repeat(auto-fit,minmax(min(100%,15rem),1fr))] gap-3">
                    {environments.map((environment) => (
                        <li
                            key={environment.id}
                            className="rounded-lg bg-zinc-50 px-4 py-3 ring-1 ring-zinc-950/10 ring-inset dark:bg-zinc-900 dark:ring-white/10"
                        >
                            {canChange ? (
                                <SwitchField>
                                    <Label className="font-mono">
                                        {environment.key}
                                        <ProtectedBadge environment={environment} />
                                    </Label>
                                    {environment.description && <Description>{environment.description}</Description>}
                                    <Switch
                                        color="green"
                                        checked={isOn(environment)}
                                        onChange={(enabled) => toggle(environment, enabled)}
                                    />
                                </SwitchField>
                            ) : (
                                <EnvironmentState environment={environment} enabled={isOn(environment)} />
                            )}
                        </li>
                    ))}
                </ul>
            )}
        </Card>
    );
}
