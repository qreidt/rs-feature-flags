import { describe, expect, it } from 'vite-plus/test';

import { isAppHref } from './app-href';

const origin = 'http://localhost:8000';

describe('isAppHref', () => {
    it.each([
        ['/flags', true],
        ['/', true],
        ['?page=2', true],
        ['http://localhost:8000/flags', true],
        ['https://localhost:8000/flags', false],
        ['https://example.com/docs', false],
        ['//example.com/docs', false],
        ['/\\example.com/docs', false],
        ['mailto:a@b.c', false],
        ['tel:+1555', false],
        ['javascript:void(0)', false],
        ['#section', false],
        ['flags', false],
        ['../flags', false],
        ['', false],
    ])('%j is an app URL: %s', (href, expected) => {
        expect(isAppHref(href, origin)).toBe(expected);
    });
});
