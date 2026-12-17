import type { RuleState, TargetingRule } from '@/types';

export type RuleMark = 'New' | 'Edited';

/** What the server compares when it lists a draft's changes, without the rule's identity and place. */
function compared(rule: TargetingRule): Omit<RuleState, 'origin_id'> {
    return {
        description: rule.description,
        conditions: rule.conditions,
        value: rule.value,
        rollout:
            rule.rollout_percentage === null
                ? null
                : { percentage: rule.rollout_percentage, hash_attribute: rule.hash_attribute },
    };
}

/** How a draft's rule differs from the live revision's rules in the same environment, if it does. */
export function ruleMark(rule: TargetingRule, live: TargetingRule[]): RuleMark | null {
    const before = live.find((candidate) => candidate.origin_id === rule.origin_id);
    if (!before) {
        return 'New';
    }

    // Both come from the same columns, so equal rules have their keys in the same order.
    return JSON.stringify(compared(before)) === JSON.stringify(compared(rule)) ? null : 'Edited';
}
