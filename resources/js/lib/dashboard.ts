import type { DraftSummary, Elsewhere, FlagState, Reach, ReaderCounts, WebhookStatus } from '@/types';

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

const relative = new Intl.RelativeTimeFormat('en', { numeric: 'auto' });
const date = new Intl.DateTimeFormat('en', { dateStyle: 'medium' });

/** How long ago, as in "5 minutes ago", or the date past a month. */
export function ago(iso: string, now: Date = new Date()): string {
    const seconds = Math.max(0, (now.getTime() - new Date(iso).getTime()) / 1000);
    const minutes = Math.floor(seconds / 60);
    const hours = Math.floor(minutes / 60);
    const days = Math.floor(hours / 24);

    if (minutes < 1) return 'just now';
    if (hours < 1) return relative.format(-minutes, 'minute');
    if (days < 1) return relative.format(-hours, 'hour');
    if (days < 30) return relative.format(-days, 'day');

    return date.format(new Date(iso));
}

/** Names the newest drafts, as in "banner, by Ana Souza" or "banner, limit and 2 more". */
export function draftsText(count: number, first: DraftSummary[]): string {
    if (count === 0) {
        return 'No open draft changes it';
    }
    if (count === 1) {
        const [draft] = first;
        return draft.by ? `${draft.flag}, by ${draft.by}` : draft.flag;
    }

    const [newest, next] = first.map((draft) => draft.flag);
    return count === 2 ? `${newest} and ${next}` : `${newest}, ${next} and ${count - 2} more`;
}

function counted(count: number, one: string, many: string): string {
    return `${count} ${count === 1 ? one : many}`;
}

/** What reads the environment, as in "2 SDK connections and 1 API key". */
export function readersText({ connections, keys }: ReaderCounts): string {
    const parts = [
        connections > 0 && counted(connections, 'SDK connection', 'SDK connections'),
        keys > 0 && counted(keys, 'API key', 'API keys'),
    ].filter((part) => part !== false);

    return parts.length > 0 ? parts.join(' and ') : 'No SDK connection or API key';
}

const webhookLabels: Record<WebhookStatus['kind'], string> = {
    healthy: 'Healthy',
    failing: 'Failing',
    gave_up: 'Gave up',
    disabled: 'Disabled',
    no_deliveries: 'No deliveries yet',
};

export function webhookLabel(status: WebhookStatus): string {
    return webhookLabels[status.kind];
}

/** When a failing webhook tries again, or that it stopped trying. Null for any other status. */
export function webhookRetryText(status: WebhookStatus, now: Date = new Date()): string | null {
    if (status.kind === 'gave_up') {
        return `Gave up after ${status.attempts} attempts`;
    }
    if (status.kind !== 'failing') {
        return null;
    }

    const minutes = Math.round((new Date(status.next_retry_at).getTime() - now.getTime()) / 60_000);
    if (minutes < 1) return 'Retrying now';
    if (minutes < 60) return `Next retry ${relative.format(minutes, 'minute')}`;

    return `Next retry ${relative.format(Math.round(minutes / 60), 'hour')}`;
}

/** The last 24 hours, as in "3 of 4 events delivered in 24 hours". */
export function webhookSentText(sent: number, delivered: number): string {
    return sent === 0
        ? 'Nothing sent in 24 hours'
        : `${delivered} of ${counted(sent, 'event', 'events')} delivered in 24 hours`;
}
