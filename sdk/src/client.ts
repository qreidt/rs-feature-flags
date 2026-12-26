import { type Attributes, type Evaluation, evaluate as evaluateFlag, type Json, type Payload } from './evaluate.js';

/** The part of `EventSource` the client uses. The browser's fits it. */
export type EventSourceLike = {
    addEventListener(type: 'payload', listener: (event: { data: string }) => void): void;
    close(): void;
};

export type EventSourceConstructor = new (url: string) => EventSourceLike;

export type ClientOptions = {
    /** Where rs-feature-flags is served, such as `https://flags.example.com`. */
    apiHost: string;
    /** The SDK connection's client key, `sdk-` and 16 letters and digits. */
    clientKey: string;
    /** For tests, and for runtimes without a global `fetch`. */
    fetch?: typeof fetch;
    /** Fetch the flags again whenever the server says they changed. */
    streaming?: boolean;
    /** For runtimes without a global `EventSource`, such as Node: pass one from a package such as `eventsource`. */
    EventSource?: EventSourceConstructor;
};

/** `unknown` is the SDK's own: a key the payload doesn't have, or no payload yet. */
export type ClientEvaluation = Evaluation | { value: null; reason: 'unknown' };

export type Client = {
    /**
     * Fetches the environment's flags. Rejects on a network error or a non-2xx status.
     * With `streaming`, the first load that succeeds opens the stream.
     */
    load(): Promise<void>;
    /** Fetches again, past the browser's cache. A failure rejects and keeps the flags already loaded. */
    refresh(): Promise<void>;
    evaluate(key: string, attributes?: Attributes): ClientEvaluation;
    /** The flag's value, or `fallback` when it's off or unknown. */
    getValue(key: string, attributes: Attributes, fallback: Json): Json;
    /** Whether the flag's value is exactly `true`. */
    isOn(key: string, attributes?: Attributes): boolean;
    /** Calls `listener` after each load or refresh that changed the flags. Returns a function that unsubscribes. */
    subscribe(listener: () => void): () => void;
    /** Closes the stream and drops every listener. Checks keep using the last flags. */
    close(): void;
};

/**
 * Goes past the browser's cache. It's for the server too: one that hasn't heard of a change yet looks for it before it
 * answers.
 */
const LATEST: RequestInit = { cache: 'no-cache' };

export function createClient(options: ClientOptions): Client {
    const url = `${options.apiHost.replace(/\/+$/, '')}/api/sdk/${encodeURIComponent(options.clientKey)}`;
    let payload: Payload | null = null;
    let content: string | null = null;
    let etag: string | null = null;
    let stream: EventSourceLike | null = null;
    let latest: string | null = null;
    let syncing = false;
    let closed = false;
    const listeners = new Set<() => void>();

    /** Fetches and applies the payload, and says whether it changed. `standIn` is the ETag to hold when the header can't be read. */
    async function update(init?: RequestInit, standIn: string | null = null): Promise<boolean> {
        // Called as a plain function: as a method of `options`, browsers' fetch throws "Illegal invocation".
        const request = options.fetch ?? globalThis.fetch;
        if (typeof request !== 'function') {
            throw new Error('No fetch available: pass one to createClient.');
        }

        // The groups held now. Another read can replace them before this one is answered.
        const held = payload;
        const query = held?.groups_version === undefined ? '' : `?groups=${encodeURIComponent(held.groups_version)}`;
        const response = await request(`${url}${query}`, init);
        if (!response.ok) {
            throw new Error(`Couldn't load flags from ${url}: ${response.status}`);
        }

        const received = withGroups((await response.json()) as Payload, held);
        const { saved_groups: groups, groups_version: version, ...flags } = received;
        const latestContent = JSON.stringify([flags, version ?? groups]);
        const changed = latestContent !== content;
        payload = received;
        etag = response.headers.get('etag') ?? standIn;
        content = latestContent;

        return changed;
    }

    function notify(): void {
        if (closed) {
            return;
        }

        for (const listener of listeners) {
            listener();
        }
    }

    async function load(): Promise<void> {
        const EventSource = options.streaming ? eventSource() : null;
        if (await update()) {
            notify();
        }

        if (EventSource && !stream && !closed) {
            stream = new EventSource(`${url}/stream`);
            stream.addEventListener('payload', (event) => {
                if (closed) {
                    return;
                }

                latest = etagIn(event.data) ?? latest;
                void sync();
            });
        }
    }

    function eventSource(): EventSourceConstructor {
        const EventSource = options.EventSource ?? globalThis.EventSource;
        if (typeof EventSource !== 'function') {
            throw new Error('No EventSource available: pass one to createClient.');
        }

        return EventSource;
    }

    /** One refresh at a time, until the client holds the stream's latest ETag or has asked for it. */
    async function sync(): Promise<void> {
        if (syncing) {
            return;
        }

        syncing = true;
        try {
            let asked: string | null = null;
            while (!closed && latest !== null && latest !== etag && latest !== asked) {
                asked = latest;
                let changed = false;
                try {
                    changed = await update(LATEST, asked);
                } catch {
                    // The flags stay as they were. The next event, or the one after a reconnect, asks again.
                    break;
                }

                if (changed) {
                    notify();
                }
            }
        } finally {
            syncing = false;
        }
    }

    async function refresh(): Promise<void> {
        if (await update(LATEST)) {
            notify();
        }
    }

    function subscribe(listener: () => void): () => void {
        listeners.add(listener);

        return () => {
            listeners.delete(listener);
        };
    }

    function close(): void {
        closed = true;
        stream?.close();
        stream = null;
        listeners.clear();
    }

    function evaluate(key: string, attributes: Attributes = {}): ClientEvaluation {
        const features = payload?.features;
        if (!features || !Object.hasOwn(features, key)) {
            return { value: null, reason: 'unknown' };
        }

        return evaluateFlag(features[key], attributes, payload?.saved_groups ?? {});
    }

    function getValue(key: string, attributes: Attributes, fallback: Json): Json {
        const { value } = evaluate(key, attributes);

        return value === null ? fallback : value;
    }

    return {
        load,
        refresh,
        evaluate,
        getValue,
        isOn: (key, attributes = {}) => getValue(key, attributes, false) === true,
        subscribe,
        close,
    };
}

/** The payload with the groups it goes with: its own, or those the client named when it asked. */
function withGroups(received: Payload, held: Payload | null): Payload {
    if (received.saved_groups !== undefined || received.groups_version === undefined) {
        return received;
    }
    // A cache that ignores query strings can answer with what another client asked for.
    if (received.groups_version !== held?.groups_version) {
        throw new Error("The flags came without their saved groups, which this client doesn't have.");
    }

    return { ...received, saved_groups: held.saved_groups };
}

function etagIn(data: string): string | null {
    try {
        const event: unknown = JSON.parse(data);

        return typeof event === 'object' && event !== null && 'etag' in event && typeof event.etag === 'string'
            ? event.etag
            : null;
    } catch {
        return null;
    }
}
