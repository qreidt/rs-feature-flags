import { readFileSync } from 'node:fs';
import { afterEach, describe, expect, it, vi } from 'vite-plus/test';

import { type ClientOptions, createClient } from './client.js';
import { type Attributes, evaluate, type Payload } from './evaluate.js';

const payload = JSON.parse(
    readFileSync(new URL('../../tests/fixtures/sdk-payload.json', import.meta.url), 'utf8'),
) as Payload;

const clientKey = 'sdk-A7qujAUg9uNhhXso';

/** A `fetch` that records each URL and answers with `respond`, the fixture by default. */
function fakeFetch(respond: () => Promise<Response> = async () => Response.json(payload)) {
    const urls: string[] = [];
    const fetch = async (input: RequestInfo | URL) => {
        urls.push(typeof input === 'string' ? input : input instanceof URL ? input.href : input.url);

        return respond();
    };

    return { urls, fetch: fetch as typeof globalThis.fetch };
}

async function loaded() {
    const server = fakeFetch();
    const client = createClient({ apiHost: 'https://flags.example.com/', clientKey, fetch: server.fetch });
    await client.load();

    return { client, urls: server.urls };
}

describe('createClient', () => {
    afterEach(() => {
        vi.unstubAllGlobals();
    });

    it('loads the payload from the endpoint', async () => {
        const { urls } = await loaded();

        expect(urls).toEqual([`https://flags.example.com/api/sdk/${clientKey}`]);
    });

    it('evaluates loaded flags as the port does', async () => {
        const { client } = await loaded();
        const users: Attributes[] = [
            {},
            { country: 'BR', id: 'u_1' },
            { country: 'US', id: 'u_8121', seats: 12, age: 30 },
            { build: 400, score: 2.5, account_id: 'acme', email: 'ana@acme.com' },
        ];

        for (const [key, flag] of Object.entries(payload.features)) {
            for (const attributes of users) {
                expect(client.evaluate(key, attributes)).toEqual(evaluate(flag, attributes, payload.saved_groups));
            }
        }
        expect(client.evaluate('checkout-redesign', { country: 'BR' })).toEqual({
            value: true,
            reason: 'rule',
            rule_id: 4,
        });
    });

    it("evaluates a group rule with the payload's groups", async () => {
        const { client } = await loaded();

        expect(client.evaluate('beta-banner', { id: 'u_3' })).toEqual({ value: true, reason: 'rule', rule_id: 11 });
        expect(client.evaluate('beta-banner', { id: 'u_9', email: 'ana@example.com' })).toEqual({
            value: true,
            reason: 'rule',
            rule_id: 12,
        });
        expect(client.evaluate('beta-banner', { id: 'u_9', email: 'ana@acme.com' })).toEqual({
            value: false,
            reason: 'default',
        });
    });

    it('loads a payload without saved_groups, whose group rules match no one', async () => {
        const { saved_groups: _, groups_version: __, ...older } = payload;
        const server = fakeFetch(async () => Response.json(older));
        const client = createClient({ apiHost: 'https://flags.example.com', clientKey, fetch: server.fetch });

        await client.load();

        expect(client.evaluate('beta-banner', { id: 'u_3' })).toEqual({ value: false, reason: 'default' });
        expect(client.isOn('checkout-redesign', { country: 'BR' })).toBe(true);
    });

    it('makes no request to check a flag', async () => {
        const { client, urls } = await loaded();

        client.evaluate('checkout-redesign', { country: 'BR' });
        client.getValue('max-upload-mb', {}, 10);
        client.isOn('checkout-redesign', { country: 'BR' });

        expect(urls).toHaveLength(1);
    });

    it.each([
        ['a server error', async () => new Response('Server Error', { status: 500 })],
        ['a network error', async () => Promise.reject(new TypeError('Failed to fetch'))],
    ])('keeps the last payload when a refresh fails with %s', async (_, failure) => {
        let respond: () => Promise<Response> = async () => Response.json(payload);
        const server = fakeFetch(() => respond());
        const client = createClient({ apiHost: 'https://flags.example.com', clientKey, fetch: server.fetch });
        await client.load();

        respond = failure;

        await expect(client.refresh()).rejects.toThrow();
        expect(client.isOn('checkout-redesign', { country: 'BR' })).toBe(true);
        expect(server.urls).toHaveLength(2);
    });

    it('rejects a first load that fails, and stays unknown', async () => {
        const server = fakeFetch(async () => new Response('Not Found', { status: 404 }));
        const client = createClient({ apiHost: 'https://flags.example.com', clientKey, fetch: server.fetch });

        await expect(client.load()).rejects.toThrow('404');
        expect(client.evaluate('checkout-redesign')).toEqual({ value: null, reason: 'unknown' });
    });

    it('says unknown for a missing key, a prototype key, or before load', async () => {
        const before = createClient({ apiHost: 'https://flags.example.com', clientKey, fetch: fakeFetch().fetch });
        const { client } = await loaded();

        expect(before.evaluate('checkout-redesign')).toEqual({ value: null, reason: 'unknown' });
        expect(client.evaluate('nope')).toEqual({ value: null, reason: 'unknown' });
        expect(client.evaluate('toString')).toEqual({ value: null, reason: 'unknown' });
    });

    it('falls back for off and unknown flags', async () => {
        const { client } = await loaded();

        expect(client.getValue('welcome-message', {}, 'Hello')).toBe('Hello');
        expect(client.getValue('nope', {}, 'Hello')).toBe('Hello');
        expect(client.getValue('max-upload-mb', {}, 10)).toBe(25);
    });

    it('is on only for the value true', async () => {
        const truthy: Payload = {
            environment: 'production',
            features: Object.fromEntries(
                [
                    ['text', 'true'],
                    ['one', 1],
                    ['yes', true],
                ].map(([key, value]) => [key, { key, enabled: true, default_value: value, rules: [] }]),
            ),
        };
        const server = fakeFetch(async () => Response.json(truthy));
        const client = createClient({ apiHost: 'https://flags.example.com', clientKey, fetch: server.fetch });
        await client.load();

        expect(client.isOn('text')).toBe(false);
        expect(client.isOn('one')).toBe(false);
        expect(client.isOn('yes')).toBe(true);
        expect(client.isOn('nope')).toBe(false);
    });

    it('uses the global fetch when none is given', async () => {
        const server = fakeFetch();
        vi.stubGlobal('fetch', server.fetch);
        const client = createClient({ apiHost: 'https://flags.example.com', clientKey });

        await client.load();

        expect(server.urls).toEqual([`https://flags.example.com/api/sdk/${clientKey}`]);
        expect(client.isOn('checkout-redesign', { country: 'PT' })).toBe(true);
    });
});

/** The fixture with `checkout-redesign` off, as after a publish. */
const published: Payload = {
    ...payload,
    features: {
        ...payload.features,
        'checkout-redesign': { ...payload.features['checkout-redesign'], enabled: false },
    },
};

/** What the server sends: no groups for a client that names their version. */
function answer({ saved_groups, ...flags }: Payload, url: string): Payload {
    const named = new URL(url).searchParams.get('groups');

    return named !== null && named === flags.groups_version ? flags : { ...flags, saved_groups };
}

/** A server whose payload and `etag` a test changes. `etag: null` hides the header, as CORS would. */
function fakeServer() {
    const state = { payload, etag: '"v1"' as string | null, fail: false, hold: null as Promise<void> | null };
    const requests: { url: string; init?: RequestInit }[] = [];
    let inFlight = 0;
    let mostInFlight = 0;

    const fetch = async (input: RequestInfo | URL, init?: RequestInit) => {
        const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
        requests.push({ url, init });
        inFlight += 1;
        mostInFlight = Math.max(mostInFlight, inFlight);
        try {
            await state.hold;
            if (state.fail) {
                return new Response('Server Error', { status: 500 });
            }

            return Response.json(answer(state.payload, url), {
                headers: state.etag === null ? {} : { etag: state.etag },
            });
        } finally {
            inFlight -= 1;
        }
    };

    return { state, requests, mostInFlight: () => mostInFlight, fetch: fetch as typeof globalThis.fetch };
}

/** An `EventSource` the test drives: it records each stream opened and sends it events. */
function fakeStreams() {
    const opened: FakeStream[] = [];

    class FakeStream {
        closed = false;
        private readonly listeners: ((event: { data: string }) => void)[] = [];

        constructor(readonly url: string) {
            opened.push(this);
        }

        addEventListener(type: string, listener: (event: { data: string }) => void) {
            if (type === 'payload') {
                this.listeners.push(listener);
            }
        }

        close() {
            this.closed = true;
        }

        emit(data: string) {
            for (const listener of this.listeners) {
                listener({ data });
            }
        }

        send(etag: string) {
            this.emit(JSON.stringify({ etag }));
        }
    }

    return { opened, EventSource: FakeStream };
}

/** Lets the client's pending promises settle; the fakes answer without timers. */
const settled = () => new Promise((resolve) => setTimeout(resolve, 0));

describe('a streaming client', () => {
    const apiHost = 'https://flags.example.com';

    afterEach(() => {
        vi.unstubAllGlobals();
    });

    async function streaming(server = fakeServer()) {
        const streams = fakeStreams();
        const client = createClient({
            apiHost,
            clientKey,
            fetch: server.fetch,
            streaming: true,
            EventSource: streams.EventSource,
        });
        await client.load();

        return { client, server, streams, stream: streams.opened[0] };
    }

    it('opens no stream without streaming', async () => {
        const server = fakeServer();
        const streams = fakeStreams();
        const client = createClient({ apiHost, clientKey, fetch: server.fetch, EventSource: streams.EventSource });

        await client.load();
        await client.refresh();

        expect(streams.opened).toEqual([]);
    });

    it('opens one stream once a load succeeds', async () => {
        const server = fakeServer();
        const streams = fakeStreams();
        const client = createClient({
            apiHost,
            clientKey,
            fetch: server.fetch,
            streaming: true,
            EventSource: streams.EventSource,
        });
        server.state.fail = true;

        await expect(client.load()).rejects.toThrow('500');
        expect(streams.opened).toEqual([]);

        server.state.fail = false;
        await client.load();
        await client.refresh();

        expect(streams.opened.map((stream) => stream.url)).toEqual([`${apiHost}/api/sdk/${clientKey}/stream`]);
    });

    it('refreshes once, past the cache, on a new ETag', async () => {
        const { client, server, stream } = await streaming();
        server.state.payload = published;
        server.state.etag = '"v2"';

        stream.send('"v2"');
        await settled();

        expect(server.requests.map((request) => request.init)).toEqual([undefined, { cache: 'no-cache' }]);
        expect(client.isOn('checkout-redesign', { country: 'BR' })).toBe(false);
    });

    it('does nothing on the ETag it holds, or an event without one', async () => {
        const { server, stream } = await streaming();

        stream.send('"v1"');
        stream.emit('not json');
        stream.emit('{"etag": 2}');
        await settled();

        expect(server.requests).toHaveLength(1);
    });

    it("refreshes on the first event alone when it can't read the ETag", async () => {
        const server = fakeServer();
        server.state.etag = null;
        const { stream } = await streaming(server);

        stream.send('"v1"');
        await settled();
        stream.send('"v1"');
        await settled();

        expect(server.requests).toHaveLength(2);
    });

    it("doesn't fetch again when a refresh got a newer payload", async () => {
        const { server, stream } = await streaming();
        server.state.payload = published;
        server.state.etag = '"v3"';

        stream.send('"v2"');
        await settled();
        stream.send('"v3"');
        await settled();

        expect(server.requests).toHaveLength(2);
    });

    it('refreshes one at a time, asking again for an ETag that came during a refresh', async () => {
        const { server, stream } = await streaming();
        let release = () => {};
        server.state.hold = new Promise((resolve) => {
            release = resolve;
        });
        server.state.etag = '"v2"';

        stream.send('"v2"');
        stream.send('"v3"');
        await settled();
        expect(server.requests).toHaveLength(2);

        release();
        await settled();

        expect(server.requests).toHaveLength(3);
        expect(server.mostInFlight()).toBe(1);
    });

    it('keeps its flags when a refresh fails, and tries again on the next event', async () => {
        const { client, server, stream } = await streaming();
        server.state.fail = true;

        stream.send('"v2"');
        await settled();
        expect(client.isOn('checkout-redesign', { country: 'BR' })).toBe(true);

        Object.assign(server.state, { fail: false, payload: published, etag: '"v2"' });
        stream.send('"v2"');
        await settled();

        expect(client.isOn('checkout-redesign', { country: 'BR' })).toBe(false);
        expect(server.requests).toHaveLength(3);
    });

    it('rejects a load without an EventSource, before fetching', async () => {
        vi.stubGlobal('EventSource', undefined);
        const server = fakeServer();
        const client = createClient({ apiHost, clientKey, fetch: server.fetch, streaming: true });

        await expect(client.load()).rejects.toThrow('No EventSource available');
        expect(server.requests).toEqual([]);
    });

    it('uses the global EventSource when none is given', async () => {
        const streams = fakeStreams();
        vi.stubGlobal('EventSource', streams.EventSource);
        const client = createClient({ apiHost, clientKey, fetch: fakeServer().fetch, streaming: true });

        await client.load();

        expect(streams.opened).toHaveLength(1);
    });

    it("takes the browser's EventSource", () => {
        // A type check: `npm run types:check` fails if the browser's constructor doesn't fit.
        const options: ClientOptions = { apiHost, clientKey, streaming: true, EventSource: globalThis.EventSource };

        expect(options.streaming).toBe(true);
    });

    it('calls subscribers once after a stream refresh, with the new flags', async () => {
        const { client, server, stream } = await streaming();
        const seen: boolean[] = [];
        client.subscribe(() => seen.push(client.isOn('checkout-redesign', { country: 'BR' })));
        server.state.payload = published;
        server.state.etag = '"v2"';

        stream.send('"v2"');
        await settled();
        stream.send('"v2"');
        await settled();

        expect(seen).toEqual([false]);
    });

    it('calls subscribers after a load or refresh only when the flags changed', async () => {
        const server = fakeServer();
        const client = createClient({ apiHost, clientKey, fetch: server.fetch });
        const listener = vi.fn();
        client.subscribe(listener);

        await client.load();
        await client.refresh();
        expect(listener).toHaveBeenCalledTimes(1);

        server.state.payload = published;
        await client.refresh();
        expect(listener).toHaveBeenCalledTimes(2);
    });

    it('stops calling a listener once it unsubscribes', async () => {
        const { client, server, stream } = await streaming();
        const kept = vi.fn();
        const dropped = vi.fn();
        client.subscribe(kept);
        const unsubscribe = client.subscribe(dropped);
        server.state.payload = published;
        server.state.etag = '"v2"';

        unsubscribe();
        stream.send('"v2"');
        await settled();

        expect(kept).toHaveBeenCalledTimes(1);
        expect(dropped).not.toHaveBeenCalled();
    });

    it('closes the stream and calls nobody after close, even for a refresh in flight', async () => {
        const { client, server, streams, stream } = await streaming();
        const listener = vi.fn();
        client.subscribe(listener);
        let release = () => {};
        server.state.hold = new Promise((resolve) => {
            release = resolve;
        });
        server.state.payload = published;
        server.state.etag = '"v2"';

        stream.send('"v2"');
        client.close();
        release();
        await settled();
        stream.send('"v3"');
        await settled();

        expect(stream.closed).toBe(true);
        expect(server.requests).toHaveLength(2);
        expect(client.isOn('checkout-redesign', { country: 'BR' })).toBe(false);

        server.state.payload = payload;
        await client.refresh();
        await client.load();

        expect(listener).not.toHaveBeenCalled();
        expect(streams.opened).toHaveLength(1);
    });
});

/** The fixture after a change to `beta-testers`, which `u_3` left and `u_9` joined. */
const regrouped: Payload = {
    ...published,
    groups_version: 'v2',
    saved_groups: { ...payload.saved_groups, 'beta-testers': { ids: ['u_9'] } },
};

describe("a client's saved groups", () => {
    const apiHost = 'https://flags.example.com';
    const url = `${apiHost}/api/sdk/${clientKey}`;
    const named = `${url}?groups=${payload.groups_version}`;

    async function loadedFrom(server = fakeServer()) {
        const client = createClient({ apiHost, clientKey, fetch: server.fetch });
        await client.load();
        const inBeta = (id: string) => client.isOn('beta-banner', { id });
        const redesigned = () => client.isOn('checkout-redesign', { country: 'BR' });

        return { client, server, inBeta, redesigned, urls: () => server.requests.map((request) => request.url) };
    }

    it('stay when only a flag changed', async () => {
        const { client, server, inBeta, redesigned, urls } = await loadedFrom();
        server.state.payload = published;

        await client.refresh();
        await client.refresh();

        expect(urls()).toEqual([url, named, named]);
        expect(redesigned()).toBe(false);
        expect(inBeta('u_3')).toBe(true);
    });

    it('change with the flags, in one request', async () => {
        const { client, server, inBeta, redesigned, urls } = await loadedFrom();
        server.state.payload = regrouped;

        await client.refresh();

        expect(urls()).toEqual([url, named]);
        expect(redesigned()).toBe(false);
        expect([inBeta('u_3'), inBeta('u_9')]).toEqual([false, true]);

        await client.refresh();

        expect(urls().at(-1)).toBe(`${url}?groups=v2`);
        expect(inBeta('u_9')).toBe(true);
    });

    it('stay with their flags when a refresh fails', async () => {
        const { client, server, inBeta, redesigned, urls } = await loadedFrom();
        Object.assign(server.state, { payload: regrouped, fail: true });

        await expect(client.refresh()).rejects.toThrow('500');
        expect([redesigned(), inBeta('u_3'), inBeta('u_9')]).toEqual([true, true, false]);

        server.state.fail = false;
        await client.refresh();

        expect(urls()).toEqual([url, named, named]);
        expect([redesigned(), inBeta('u_3'), inBeta('u_9')]).toEqual([false, false, true]);
    });

    it('never mix with the flags of a read that was answered late', async () => {
        const server = fakeServer();
        let release = () => {};
        const late = new Promise<void>((resolve) => {
            release = resolve;
        });
        const client = createClient({
            apiHost,
            clientKey,
            fetch: async (input, init) => {
                const response = await server.fetch(input, init);
                if (server.requests.length === 2) {
                    await late;
                }

                return response;
            },
        });
        await client.load();
        const first = client.refresh();
        await settled();
        server.state.payload = regrouped;
        await client.refresh();
        expect(client.isOn('beta-banner', { id: 'u_9' })).toBe(true);

        release();
        await first;

        // The old flags are back, and so are their groups.
        expect(client.isOn('checkout-redesign', { country: 'BR' })).toBe(true);
        expect(client.isOn('beta-banner', { id: 'u_3' })).toBe(true);
        expect(client.isOn('beta-banner', { id: 'u_9' })).toBe(false);
    });

    it('come with every answer of a server that names no version', async () => {
        const { groups_version: _, ...older } = payload;
        const server = fakeServer();
        server.state.payload = older;
        const { client, inBeta, urls } = await loadedFrom(server);
        const listener = vi.fn();
        client.subscribe(listener);

        await client.refresh();
        expect(listener).not.toHaveBeenCalled();
        server.state.payload = { ...older, saved_groups: regrouped.saved_groups };
        await client.refresh();

        expect(urls()).toEqual([url, url, url]);
        expect(listener).toHaveBeenCalledTimes(1);
        expect([inBeta('u_3'), inBeta('u_9')]).toEqual([false, true]);
    });

    it("are never missing: flags without groups that the client doesn't have are refused", async () => {
        const { saved_groups: _, ...flags } = regrouped;
        const respond = { payload: flags as Payload };
        const server = fakeFetch(async () => Response.json(respond.payload));
        const client = createClient({ apiHost, clientKey, fetch: server.fetch });

        await expect(client.load()).rejects.toThrow('without their saved groups');
        expect(client.evaluate('beta-banner')).toEqual({ value: null, reason: 'unknown' });

        respond.payload = payload;
        await client.load();
        respond.payload = flags;

        await expect(client.refresh()).rejects.toThrow('without their saved groups');
        expect(client.isOn('beta-banner', { id: 'u_3' })).toBe(true);
        expect(client.isOn('checkout-redesign', { country: 'BR' })).toBe(true);
    });
});
