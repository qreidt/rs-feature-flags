import { describeCondition, groupKindOf, operatorWords, type SentencePart } from '@/lib/targeting-rules';
import type { Change, Condition, GroupSummary, Rollout, RuleState } from '@/types';

type EnvironmentChange = Exclude<Change, { kind: 'default_value' }>;

/** "no changes", "1 change" or "3 changes". */
export function changeCount(changes: number): string {
    if (changes === 0) {
        return 'no changes';
    }

    return changes === 1 ? '1 change' : `${changes} changes`;
}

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

/** How many unchanged values of a list a comparison shows before "and 96 more". */
const UNCHANGED_SHOWN = 4;

const plain = (text: string): SentencePart => ({ text, code: false });

/**
 * The condition that each of `conditions` was, or became, in `others`: an equal one, else one with its
 * attribute and operator, else one with its attribute. None is taken twice.
 */
function pairUp(conditions: Condition[], others: Condition[]): (Condition | undefined)[] {
    const left = [...others];
    const pairs: (Condition | undefined)[] = conditions.map(() => undefined);
    const alike: ((a: Condition, b: Condition) => boolean)[] = [
        (a, b) =>
            a.attribute === b.attribute && a.operator === b.operator && a.values.join('\n') === b.values.join('\n'),
        (a, b) => a.attribute === b.attribute && a.operator === b.operator,
        (a, b) => a.attribute === b.attribute,
    ];

    for (const matches of alike) {
        conditions.forEach((condition, index) => {
            const at = pairs[index] ? -1 : left.findIndex((other) => matches(condition, other));
            if (at !== -1) {
                [pairs[index]] = left.splice(at, 1);
            }
        });
    }

    return pairs;
}

/**
 * A condition beside its pair. Values the pair doesn't have come first and all show, so a long list
 * never hides the one that changed.
 */
function compareCondition(condition: Condition, pair: Condition | undefined, groups: GroupSummary[]): SentencePart[] {
    const { operator, values } = condition;
    const kind = groupKindOf(operator);
    const isKept = (value: string) =>
        pair !== undefined && groupKindOf(pair.operator) === kind && pair.values.includes(value);
    const changed = values.filter((value) => !isKept(value));
    const [subject, , ...rest] = describeCondition(
        { ...condition, values: [...changed, ...values.filter(isKept)] },
        groups,
        changed.length + UNCHANGED_SHOWN,
    );

    return [
        { ...subject, changed: !pair },
        plain(' '),
        { ...plain(operatorWords[operator]), changed: pair?.operator !== operator },
        plain(' '),
        // A group is one value: its name, then its size.
        ...rest.map((part, index) => ({
            ...part,
            changed: kind ? index === 0 && changed.length > 0 : part.code && !isKept(part.text),
        })),
    ];
}

type DescribeOptions = {
    /** The rule's other version, to flag what that one doesn't have. */
    against?: RuleState;
    /** How many values of a list to show when there's nothing to compare. */
    limit?: number;
};

/** A rule as one sentence: "If `country` is one of `BR`, `PT`, serve `true` to 25% of users by `id`". */
export function describeRule(
    { conditions, value, rollout }: RuleState,
    groups: GroupSummary[],
    { against, limit }: DescribeOptions = {},
): SentencePart[] {
    const pairs = against && pairUp(conditions, against.conditions);
    const clauses = conditions.flatMap((condition, index) => [
        plain(index === 0 ? 'If ' : ' and '),
        ...(pairs ? compareCondition(condition, pairs[index], groups) : describeCondition(condition, groups, limit)),
    ]);

    const text = JSON.stringify(value);
    const served = { text, code: true, changed: against && JSON.stringify(against.value) !== text };
    const share: SentencePart[] = rollout
        ? [
              {
                  ...plain(`${rollout.percentage}%`),
                  changed: against && against.rollout?.percentage !== rollout.percentage,
              },
              plain(' of users by '),
              {
                  text: rollout.hash_attribute,
                  code: true,
                  changed: against && against.rollout?.hash_attribute !== rollout.hash_attribute,
              },
          ]
        : [];

    if (conditions.length > 0) {
        return [...clauses, plain(', serve '), served, ...(rollout ? [plain(' to '), ...share] : [])];
    }

    return rollout
        ? [...share, plain(' get '), served]
        : [{ ...plain('Everyone'), changed: against && against.conditions.length > 0 }, plain(' gets '), served];
}

/** "10% of users by id" as plain text, or "everyone it matches" without a rollout. */
export function rolloutText(rollout: Rollout | null): string {
    return rollout ? `${rollout.percentage}% of users by ${rollout.hash_attribute}` : 'everyone it matches';
}

/**
 * Who keeps the value when a rollout changes. A user's bucket comes from the attribute, so a larger
 * share by the same one only adds users, and another attribute picks them again.
 */
export function rolloutNote(from: Rollout | null, to: Rollout | null): string {
    if (from && to && from.hash_attribute !== to.hash_attribute) {
        return `Splitting by ${to.hash_attribute} picks other users, so some who get this value now can lose it.`;
    }

    return (to?.percentage ?? 100) > (from?.percentage ?? 100)
        ? 'Everyone already in the rollout stays in it.'
        : 'Some users who get this value now will lose it.';
}

/** "production", "production and staging", or "development, staging and production". */
export function keyList(keys: string[]): string {
    return keys.length <= 1 ? (keys[0] ?? '') : `${keys.slice(0, -1).join(', ')} and ${keys[keys.length - 1]}`;
}

/** Where publishing changes something for apps. Only a default value can reach nowhere, with every switch off. */
export function reachText(keys: string[]): string {
    return keys.length > 0
        ? `Publishing reaches ${keyList(keys)}.`
        : 'Publishing reaches no environment yet, as the flag is off in all of them.';
}

/** Why an editor can't publish: the protected environments the draft reaches. */
export function blockedMessage(keys: string[]): string {
    return `An admin has to publish changes to ${keyList(keys)}`;
}
