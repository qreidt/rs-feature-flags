import { Badge } from '@/components/catalyst/badge';
import type { DataType } from '@/types';

// The flag type badge's colors, so a string reads the same on both.
const colors = {
    string: 'amber',
    number: 'violet',
    boolean: 'sky',
    enum: 'teal',
} as const;

export function DataTypeBadge({ type }: { type: DataType }) {
    return <Badge color={colors[type]}>{type}</Badge>;
}
