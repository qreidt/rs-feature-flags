import type { LinkTab } from '@/components/link-tabs';
import type { FlagHeader } from '@/types';

export type FlagTab = 'overview' | 'review' | 'test' | 'history';

/** Where choosing a revision leads: it stays on Test, and the other tabs open Overview. */
export function revisionPage(key: string, tab: FlagTab): string {
    return tab === 'test' ? `/flags/${key}/evaluations/create` : `/flags/${key}`;
}

/** A flag's tabs. Overview and Test show a revision, and keep to the live one once asked to. */
export function flagTabs(key: string, { draft, viewing_live }: FlagHeader, current: FlagTab): LinkTab[] {
    const view = viewing_live ? '?view=live' : '';

    return [
        { name: 'Overview', href: `${revisionPage(key, 'overview')}${view}`, current: current === 'overview' },
        {
            name: 'Review and publish',
            href: `/flags/${key}/draft`,
            current: current === 'review',
            count: draft?.changes,
            pending: true,
        },
        { name: 'Test', href: `${revisionPage(key, 'test')}${view}`, current: current === 'test' },
        { name: 'History', href: `/flags/${key}/revisions`, current: current === 'history' },
    ];
}
