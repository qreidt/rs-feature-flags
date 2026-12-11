import { readsAttribute } from '@/lib/targeting-rules';
import type { Attribute, AttributeUse, TargetingRule } from '@/types';

const count = (n: number, one: string, many: string) => `${n.toLocaleString('en-US')} ${n === 1 ? one : many}`;

/** "3 rules, 1 group", or nothing when no rule or group names the attribute. */
export function describeUse({ rules, groups }: AttributeUse): string {
    return [rules > 0 && count(rules, 'rule', 'rules'), groups > 0 && count(groups, 'group', 'groups')]
        .filter(Boolean)
        .join(', ');
}

/**
 * The attributes a rule names that the schema lacks, each once: its conditions' in order, then a
 * rollout's hash attribute. With an empty schema rules take any name, so none is stray.
 */
export function strayAttributes(
    rule: Pick<TargetingRule, 'conditions' | 'rollout_percentage' | 'hash_attribute'>,
    schema: Attribute[],
): string[] {
    if (schema.length === 0) {
        return [];
    }

    const named = rule.conditions
        .filter((condition) => readsAttribute(condition.operator))
        .map((condition) => condition.attribute);
    if (rule.rollout_percentage !== null) {
        named.push(rule.hash_attribute);
    }

    const declared = new Set(schema.map((attribute) => attribute.key));

    return [...new Set(named)].filter((key) => !declared.has(key));
}
