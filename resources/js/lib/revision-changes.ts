import type { Change, Rollout } from '@/types';

type EnvironmentChange = Exclude<Change, { kind: 'default_value' }>;

/** The changes in each environment, by its id, in the order the server listed them. */
export function changesByEnvironment(changes: Change[]): Map<number, EnvironmentChange[]> {
    const grouped = new Map<number, EnvironmentChange[]>();
    for (const change of changes) {
        if (change.kind !== 'default_value') {
            grouped.set(change.environment_id, [...(grouped.get(change.environment_id) ?? []), change]);
        }
    }

    return grouped;
}

/** The new default value, if the revision changes it. */
export function defaultValueChange(changes: Change[]): Extract<Change, { kind: 'default_value' }> | undefined {
    return changes.find((change) => change.kind === 'default_value');
}

/** "10% of users by `id`" as plain text, or "everyone it matches" without a rollout. */
export function rolloutText(rollout: Rollout | null): string {
    return rollout ? `${rollout.percentage}% by ${rollout.hash_attribute}` : 'everyone it matches';
}

/** "production", "production and staging", or "development, staging and production". */
function list(keys: string[]): string {
    return keys.length <= 1 ? (keys[0] ?? '') : `${keys.slice(0, -1).join(', ')} and ${keys[keys.length - 1]}`;
}

/** Why an editor can't publish: the protected environments the draft reaches. */
export function blockedMessage(keys: string[]): string {
    return `An admin has to publish changes to ${list(keys)}`;
}
