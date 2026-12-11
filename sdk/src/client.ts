import { type Attributes, type Evaluation, evaluate as evaluateFlag, type Json, type Payload } from './evaluate.js';

export type ClientOptions = {
    /** Where rs-feature-flags is served, such as `https://flags.example.com`. */
    apiHost: string;
    /** The SDK connection's client key, `sdk-` and 16 letters and digits. */
    clientKey: string;
    /** For tests, and for runtimes without a global `fetch`. */
    fetch?: typeof fetch;
};

/** `unknown` is the SDK's own: a key the payload doesn't have, or no payload yet. */
export type ClientEvaluation = Evaluation | { value: null; reason: 'unknown' };

export type Client = {
    /** Fetches the environment's flags. Rejects on a network error or a non-2xx status. */
    load(): Promise<void>;
    /** Fetches again. A failure rejects and keeps the flags already loaded. */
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

    async function load(): Promise<void> {
        // Called as a plain function: as a method of `options`, browsers' fetch throws "Illegal invocation".
        const request = options.fetch ?? globalThis.fetch;
        if (typeof request !== 'function') {
            throw new Error('No fetch available: pass one to createClient.');
        }

        const response = await request(url);
        if (!response.ok) {
            throw new Error(`Couldn't load flags from ${url}: ${response.status}`);
        }

        payload = (await response.json()) as Payload;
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
        refresh: load,
        evaluate,
        getValue,
        isOn: (key, attributes = {}) => getValue(key, attributes, false) === true,
    };
}
