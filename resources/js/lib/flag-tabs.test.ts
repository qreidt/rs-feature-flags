import { describe, expect, it } from 'vite-plus/test';
import type { FlagHeader } from '@/types';
import { flagTabs, type FlagTab } from './flag-tabs';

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
        expect(hrefs(header())).toEqual(['/flags/checkout-redesign', '/flags/checkout-redesign/revisions']);
    });

    it('keeps the live view on the tabs that show a revision', () => {
        const viewingLive = header({ draft: { number: 2, changes: 1 }, viewing_live: true });

        expect(hrefs(viewingLive)).toEqual([
            '/flags/checkout-redesign?view=live',
            '/flags/checkout-redesign/revisions',
        ]);
    });

    it.each<FlagTab>(['overview', 'history'])('marks %s as the current one', (current) => {
        const names = { overview: 'Overview', history: 'History' };
        const marked = flagTabs('checkout-redesign', header(), current).filter((tab) => tab.current);

        expect(marked.map((tab) => tab.name)).toEqual([names[current]]);
    });
});
