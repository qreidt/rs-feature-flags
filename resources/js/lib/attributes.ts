import type { AttributeUse } from '@/types';

const count = (n: number, one: string, many: string) => `${n.toLocaleString('en-US')} ${n === 1 ? one : many}`;

/** "3 rules, 1 group", or nothing when no rule or group names the attribute. */
export function describeUse({ rules, groups }: AttributeUse): string {
    return [rules > 0 && count(rules, 'rule', 'rules'), groups > 0 && count(groups, 'group', 'groups')]
        .filter(Boolean)
        .join(', ');
}
