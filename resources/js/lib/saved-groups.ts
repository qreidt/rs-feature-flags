import type { GroupSummary } from '@/types';

/** The most IDs a group holds, as the server checks it. Every payload using a group carries them all. */
export const MAX_IDS = 10_000;

/** The server's split: lines and commas, trimmed, without blanks or repeats, keeping the first of each. */
export function idsFromText(text: string): string[] {
    const ids = text
        .split(/[\n,]/)
        .map((id) => id.trim())
        .filter((id) => id !== '');

    return [...new Set(ids)];
}

const count = (n: number, one: string, many: string) => `${n.toLocaleString('en-US')} ${n === 1 ? one : many}`;

/** "1,204 IDs" or "2 conditions". */
export function groupSize({
    kind,
    id_count,
    condition_count,
}: Pick<GroupSummary, 'kind' | 'id_count' | 'condition_count'>) {
    return kind === 'ids' ? count(id_count, 'ID', 'IDs') : count(condition_count, 'condition', 'conditions');
}
