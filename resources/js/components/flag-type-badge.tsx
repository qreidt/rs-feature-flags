import { Badge } from '@/components/catalyst/badge';
import type { ValueType } from '@/types';

const colors = {
    boolean: 'sky',
    string: 'amber',
    number: 'violet',
    json: 'emerald',
} as const;

export function FlagTypeBadge({ type }: { type: ValueType }) {
    return <Badge color={colors[type]}>{type}</Badge>;
}
