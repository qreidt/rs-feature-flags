import { describe, expect, it } from 'vite-plus/test';
import { pageHref } from './paginator';

describe('pageHref', () => {
    it.each([
        ['http://localhost:8000/flags?page=2', '?page=2'],
        ['http://localhost:8000/flags?project=checkout&search=pay&page=2', '?project=checkout&search=pay&page=2'],
    ])('%s links to %s', (url, href) => {
        expect(pageHref(url)).toBe(href);
    });
});
