import { describe, expect, it } from 'vite-plus/test';
import type { FlagHeader, OpenDraft } from '@/types';
import { flagTabs, type FlagTab, revisionPage } from './flag-tabs';

const header = (change: Partial<FlagHeader> = {}): FlagHeader => ({
    project: null,
    live: 1,
    draft: null,
    viewing_live: false,
    ...change,
});

const hrefs = (header: FlagHeader) => flagTabs('checkout-redesign', header, 'overview').map((tab) => tab.href);

describe('flagTabs', () => {
    it('links each tab to its own page', () => {
        expect(hrefs(header())).toEqual([
            '/flags/checkout-redesign',
            '/flags/checkout-redesign/draft',
            '/flags/checkout-redesign/evaluations/create',
            '/flags/checkout-redesign/revisions',
        ]);
    });

    it('keeps the live view on the tabs that show a revision', () => {
        const viewingLive = header({ draft: { number: 2, changes: 1 }, viewing_live: true });

        expect(hrefs(viewingLive)).toEqual([
            '/flags/checkout-redesign?view=live',
            '/flags/checkout-redesign/draft',
            '/flags/checkout-redesign/evaluations/create?view=live',
            '/flags/checkout-redesign/revisions',
        ]);
    });

    it.each<[OpenDraft | null, number | undefined]>([
        [null, undefined],
        [{ number: 2, changes: 0 }, 0],
        [{ number: 2, changes: 3 }, 3],
    ])('with draft %j, Review counts %j', (draft, count) => {
        const [, review] = flagTabs('checkout-redesign', header({ draft }), 'overview');

        expect(review.count).toBe(count);
    });

    it.each<[FlagTab, string]>([
        ['overview', 'Overview'],
        ['review', 'Review and publish'],
        ['test', 'Test'],
        ['history', 'History'],
    ])('marks %s as the current one', (current, name) => {
        const marked = flagTabs('checkout-redesign', header(), current).filter((tab) => tab.current);

        expect(marked.map((tab) => tab.name)).toEqual([name]);
    });
});

describe('revisionPage', () => {
    it.each<[FlagTab, string]>([
        ['overview', '/flags/checkout-redesign'],
        ['review', '/flags/checkout-redesign'],
        ['test', '/flags/checkout-redesign/evaluations/create'],
        ['history', '/flags/checkout-redesign'],
    ])('from %s opens %s', (tab, href) => {
        expect(revisionPage('checkout-redesign', tab)).toBe(href);
    });
});
