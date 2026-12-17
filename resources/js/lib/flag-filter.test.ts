import { describe, expect, it } from 'vite-plus/test';
import { type FlagFilter, flagsHref } from './flag-filter';

const none: FlagFilter = { project: null, search: null, status: null };

describe('flagsHref', () => {
    it.each<[string, FlagFilter, string]>([
        ['no filter', none, '/flags'],
        ['a project', { ...none, project: 'checkout' }, '/flags?project=checkout'],
        [
            'all three',
            { project: 'none', search: 'pay', status: 'draft' },
            '/flags?project=none&search=pay&status=draft',
        ],
        ['a blank search', { ...none, search: '  ' }, '/flags'],
        ['a search with spaces around it', { ...none, search: ' pay ' }, '/flags?search=pay'],
        ['a search to escape', { ...none, search: 'a&b=c' }, '/flags?search=a%26b%3Dc'],
    ])('%s', (_case, filter, href) => {
        expect(flagsHref(filter)).toBe(href);
    });
});
