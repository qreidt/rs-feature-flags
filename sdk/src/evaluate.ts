// A line-for-line port of `src/evaluation.rs`. Both run `tests/fixtures/evaluation-cases.json`
// and `tests/fixtures/bucket-cases.json`, so change them together.

export type Json = null | boolean | number | string | Json[] | { [key: string]: Json };

export type Operator =
    | 'equals'
    | 'not_equals'
    | 'in'
    | 'not_in'
    | 'contains'
    | 'greater_than'
    | 'greater_than_or_equal'
    | 'less_than'
    | 'less_than_or_equal'
    | 'in_group'
    | 'not_in_group'
    | 'matches_group'
    | 'not_matches_group';

export type Condition = { attribute: string; operator: Operator; values: string[] };

/** The share of matching users a rule serves, picked by the bucket of one attribute. */
export type Rollout = { percentage: number; hash_attribute: string };

export type RuleDefinition = {
    id: number;
    conditions: Condition[];
    /** Missing or `null` serves every user who matches the conditions. */
    rollout?: Rollout | null;
    value: Json;
};

/** Everything evaluation needs about one flag in one environment. */
export type FlagDefinition = {
    /** Seeds every bucket, so a user keeps theirs in each environment and rule. */
    key: string;
    enabled: boolean;
    /** Missing for an off flag, which never serves it. */
    default_value?: Json;
    /** In position order. */
    rules: RuleDefinition[];
};

/** A saved group's members: a list of IDs, or conditions that must all match and never name a group. */
export type SavedGroup = { ids: string[] } | { conditions: Condition[] };

/** Saved groups by key. */
export type SavedGroups = Record<string, SavedGroup>;

/** What `GET /api/sdk/{client_key}` serves: every flag of one environment, by key. */
export type Payload = {
    environment: string;
    features: Record<string, FlagDefinition>;
    /** Changes when the groups do. Missing from an older server. */
    groups_version?: string;
    /**
     * Only the groups the features' rules name. Left out for a client that has them, which `groups_version` tells.
     * Without that either, from an older server, there are none.
     */
    saved_groups?: SavedGroups;
};

/** A user's attributes. Only what JSON can carry compares: text, finite numbers and booleans. */
export type Attributes = Record<string, unknown>;

export type Evaluation =
    | { value: null; reason: 'off' }
    | { value: Json; reason: 'rule'; rule_id: number }
    | { value: Json; reason: 'default' };

export function evaluate(flag: FlagDefinition, attributes: Attributes, savedGroups: SavedGroups = {}): Evaluation {
    if (!flag.enabled) {
        return { value: null, reason: 'off' };
    }

    const matching = flag.rules.find(
        (rule) =>
            rule.conditions.every((condition) => matches(condition, attributes, savedGroups)) &&
            (rule.rollout == null || includes(rule.rollout, flag.key, attributes)),
    );

    return matching
        ? { value: matching.value, reason: 'rule', rule_id: matching.id }
        : { value: flag.default_value ?? null, reason: 'default' };
}

/**
 * An unknown group, or one of the wrong kind, fails the condition, `not_` operators included, as a
 * missing attribute does.
 */
function matches(condition: Condition, attributes: Attributes, groups: SavedGroups): boolean {
    const values = condition.values;
    const first = values.at(0);
    const group = first !== undefined && Object.hasOwn(groups, first) ? groups[first] : undefined;

    if (condition.operator === 'matches_group' || condition.operator === 'not_matches_group') {
        if (group === undefined || !('conditions' in group)) {
            return false;
        }
        const all = group.conditions.every((member) => matches(member, attributes, {}));

        return all === (condition.operator === 'matches_group');
    }

    const actual = text(attribute(attributes, condition.attribute));
    if (actual === null) {
        return false;
    }
    const ids = group !== undefined && 'ids' in group ? idSet(group.ids) : null;

    switch (condition.operator) {
        case 'equals':
            return first === actual;
        case 'not_equals':
            return first !== undefined && first !== actual;
        case 'in':
            return values.includes(actual);
        case 'not_in':
            return !values.includes(actual);
        case 'contains':
            return first !== undefined && actual.includes(first);
        case 'greater_than':
            return ordered(actual, first, (order) => order > 0);
        case 'greater_than_or_equal':
            return ordered(actual, first, (order) => order >= 0);
        case 'less_than':
            return ordered(actual, first, (order) => order < 0);
        case 'less_than_or_equal':
            return ordered(actual, first, (order) => order <= 0);
        case 'in_group':
            return ids !== null && ids.has(actual);
        case 'not_in_group':
            return ids !== null && !ids.has(actual);
    }
}

const idSets = new WeakMap<string[], Set<string>>();

/** An ID group's list as a set, built once per loaded list, so 10,000 IDs aren't scanned per check. */
function idSet(ids: string[]): Set<string> {
    let set = idSets.get(ids);
    if (set === undefined) {
        set = new Set(ids);
        idSets.set(ids, set);
    }

    return set;
}

/** Both sides are numbers, and their order, `-1`, `0` or `1`, passes `test`. */
function ordered(actual: string, expected: string | undefined, test: (order: number) => boolean): boolean {
    const left = number(actual);
    const right = expected === undefined ? null : number(expected);
    if (left === null || right === null) {
        return false;
    }

    return test(left < right ? -1 : left > right ? 1 : 0);
}

/**
 * A missing or `null` hash attribute, an array or an object has no bucket, so the user
 * is never in.
 */
function includes(rollout: Rollout, flagKey: string, attributes: Attributes): boolean {
    const value = text(attribute(attributes, rollout.hash_attribute));

    return value !== null && bucket(flagKey, value) < rollout.percentage * 100;
}

/** Own keys only, as `JSON.stringify` would send them. */
function attribute(attributes: Attributes, name: string): unknown {
    return Object.hasOwn(attributes, name) ? attributes[name] : undefined;
}

/** `null`, arrays, objects and what JSON can't carry have no text, so they fail every condition. */
function text(value: unknown): string | null {
    switch (typeof value) {
        case 'string':
            return value;
        case 'number':
            return Number.isFinite(value) ? String(value) : null;
        case 'boolean':
            return String(value);
        default:
            return null;
    }
}

/**
 * A user's place from 0 to 9,999 in every rollout of a flag. Hashing the first hash's text
 * again spreads sequential ids such as `u_1` and `u_2` evenly.
 */
export function bucket(flagKey: string, value: string): number {
    const first = fnv1a32(encoder.encode(`${flagKey}:${value}`));

    return fnv1a32(encoder.encode(String(first))) % 10_000;
}

const encoder = new TextEncoder();

/** FNV-1a, 32 bits. `Math.imul` and `>>> 0` keep JavaScript in unsigned 32-bit math. */
function fnv1a32(bytes: Uint8Array): number {
    let hash = 2_166_136_261;
    for (const byte of bytes) {
        hash = Math.imul(hash ^ byte, 16_777_619) >>> 0;
    }

    return hash;
}

/**
 * Exactly a JSON number: no surrounding spaces, `+`, `NaN` or `Infinity`. `serde_json` refuses
 * numbers out of `f64`'s range, where `JSON.parse` gives `Infinity`, so those aren't numbers either.
 */
function number(text: string): number | null {
    if (text.trim() !== text) {
        return null;
    }
    try {
        const parsed: unknown = JSON.parse(text);

        return typeof parsed === 'number' && Number.isFinite(parsed) ? parsed : null;
    } catch {
        return null;
    }
}
