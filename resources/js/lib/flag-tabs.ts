import type { LinkTab } from '@/components/link-tabs';
import type { FlagHeader } from '@/types';

export type FlagTab = 'overview' | 'history';

/** A flag's tabs. The one that shows a revision keeps showing the live one, once asked to. */
export function flagTabs(key: string, { viewing_live }: FlagHeader, current: FlagTab): LinkTab[] {
    const page = `/flags/${key}`;
    const view = viewing_live ? '?view=live' : '';

    return [
        { name: 'Overview', href: `${page}${view}`, current: current === 'overview' },
        { name: 'History', href: `${page}/revisions`, current: current === 'history' },
    ];
}
