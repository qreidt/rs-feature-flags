import { describe, expect, it } from 'vite-plus/test';

import { sdkSnippet } from './sdk-snippet';

describe('sdkSnippet', () => {
    const snippet = sdkSnippet('https://flags.example.com', 'sdk-A7qujAUg9uNhhXso');

    it('starts with the import', () => {
        expect(snippet.split('\n')[0]).toBe("import { createClient } from '@rs-feature-flags/sdk';");
    });

    it('fills in the app URL and the key', () => {
        expect(snippet).toContain("apiHost: 'https://flags.example.com',");
        expect(snippet).toContain("clientKey: 'sdk-A7qujAUg9uNhhXso',");
    });

    it('loads before checking a flag', () => {
        expect(snippet.indexOf('await flags.load();')).toBeLessThan(snippet.indexOf('flags.isOn('));
    });

    it('streams changes, and subscribes once loaded', () => {
        expect(snippet).toContain('    streaming: true,');
        expect(snippet.indexOf('await flags.load();')).toBeLessThan(snippet.indexOf('flags.subscribe('));
    });
});
