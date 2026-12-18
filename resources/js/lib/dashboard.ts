import type { DraftSummary, Elsewhere, EnvironmentHealth, FlagState, HourlyPoint, Reach, WebhookStatus } from '@/types';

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

const number = new Intl.NumberFormat('en');
const compactNumber = new Intl.NumberFormat('en', { notation: 'compact', maximumSignificantDigits: 3 });

/** A count with its noun, as in "1 request" or "14,310 requests". */
export function counted(count: number, one: string, many: string): string {
    return `${number.format(count)} ${count === 1 ? one : many}`;
}

/** A count in a few characters, as in "14.3K". */
export function compact(count: number): string {
    return compactNumber.format(count);
}

const healthLabels: Record<EnvironmentHealth, string> = {
    failing: 'Failing',
    no_readers: 'No readers',
    quiet: 'Quiet',
    healthy: 'Healthy',
};

export function healthLabel(health: EnvironmentHealth): string {
    return healthLabels[health];
}

const WEEK = 7 * 24 * 60 * 60 * 1000;

/** A reader with no request in 7 days, or none ever, gets the amber mark. */
export function silent(lastUsedAt: string | null, now: Date = new Date()): boolean {
    return lastUsedAt === null || now.getTime() - new Date(lastUsedAt).getTime() >= WEEK;
}

/** Under the requests tile: the share answered 304, or when the last request came. */
export function trafficText(hourly: HourlyPoint[], lastRequest: string | null, now: Date = new Date()): string {
    const requests = hourly.reduce((sum, point) => sum + point.requests, 0);
    const unchanged = hourly.reduce((sum, point) => sum + point.unchanged, 0);

    if (requests > 0) {
        return `${Math.round((unchanged / requests) * 100)}% answered unchanged (304)`;
    }

    return lastRequest ? `Last request ${ago(lastRequest, now)}` : 'No request yet';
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
