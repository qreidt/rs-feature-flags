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
};

export function createClient(options: ClientOptions): Client {
    const url = `${options.apiHost.replace(/\/+$/, '')}/api/sdk/${encodeURIComponent(options.clientKey)}`;
    let payload: Payload | null = null;
    let body: string | null = null;
    let etag: string | null = null;
    let stream: EventSourceLike | null = null;
    let latest: string | null = null;
    let syncing = false;

    /** Fetches and applies the payload, and says whether it changed. `standIn` is the ETag to hold when the header can't be read. */
    async function update(init?: RequestInit, standIn: string | null = null): Promise<boolean> {
        // Called as a plain function: as a method of `options`, browsers' fetch throws "Illegal invocation".
        const request = options.fetch ?? globalThis.fetch;
        if (typeof request !== 'function') {
            throw new Error('No fetch available: pass one to createClient.');
        }

        const response = await request(url, init);
        if (!response.ok) {
            throw new Error(`Couldn't load flags from ${url}: ${response.status}`);
        }

        const text = await response.text();
        payload = JSON.parse(text) as Payload;
        etag = response.headers.get('etag') ?? standIn;
        const changed = text !== body;
        body = text;

        return changed;
    }

    async function load(): Promise<void> {
        const EventSource = options.streaming ? eventSource() : null;
        await update();

        if (EventSource && !stream) {
            stream = new EventSource(`${url}/stream`);
            stream.addEventListener('payload', (event) => {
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
        let asked: string | null = null;
        try {
            while (latest !== null && latest !== etag && latest !== asked) {
                asked = latest;
                await update({ cache: 'no-cache' }, asked);
            }
        } catch {
            // The flags stay as they were. The next event, or the one after a reconnect, asks again.
        } finally {
            syncing = false;
        }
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
        refresh: async () => {
            await update({ cache: 'no-cache' });
        },
        evaluate,
        getValue,
        isOn: (key, attributes = {}) => getValue(key, attributes, false) === true,
    };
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
