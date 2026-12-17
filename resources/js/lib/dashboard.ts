import type { Elsewhere, FlagState, Reach } from '@/types';

/** The dashboard's filters, as the server read them from the URL. */
export type DashboardFilter = {
    /** The environment shown, when the URL names one. */
    environment: string | null;
    /** `1` for the flags that read differently somewhere else. */
    differs: '1' | null;
};

/** The dashboard under these filters, from its first page. An empty one stays out of the URL. */
export function dashboardHref({ environment, differs }: DashboardFilter): string {
    const query = new URLSearchParams();

    if (environment) query.set('environment', environment);
    if (differs) query.set('differs', differs);

    return query.size > 0 ? `/dashboard?${query}` : '/dashboard';
}

/** What a flag serves in one environment, in a few words. */
export function stateText(state: FlagState): string {
    switch (state.kind) {
        case 'off':
            return 'Off';
        case 'rollout':
            return state.count === 1 ? `${state.percent}% rollout` : `${state.count} rollouts`;
        case 'rules':
            return state.count === 1 ? '1 rule' : `${state.count} rules`;
        case 'default':
            return 'Default value';
    }
}

const list = new Intl.ListFormat('en', { style: 'long', type: 'conjunction' });

function reachText(reach: Reach): string {
    switch (reach.kind) {
        case 'off':
            return 'Off';
        case 'on':
            return 'On';
        case 'percent':
            return `${reach.percent}%`;
    }
}

/** How the other environments read, as in "Off in development; 10% in staging". */
export function elsewhereText(groups: Elsewhere[]): string {
    if (groups.length === 0) {
        return 'Same everywhere';
    }

    return groups.map((group) => `${reachText(group.reach)} in ${list.format(group.environments)}`).join('; ');
}
