import { readFileSync } from 'node:fs';
import { afterEach, describe, expect, it, vi } from 'vite-plus/test';

import { createClient } from './client.js';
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
        const { saved_groups: _, ...older } = payload;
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
