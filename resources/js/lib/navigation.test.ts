import { describe, expect, it } from 'vite-plus/test';
import { currentItem, visibleGroups } from '@/lib/navigation';
import type { Can } from '@/types';

const admin: Can = {
    manage_flags: true,
    manage_environments: true,
    manage_sdk_connections: true,
    manage_api_keys: true,
    manage_users: true,
    manage_projects: true,
    manage_saved_groups: true,
    manage_attributes: true,
    manage_webhooks: true,
};
const viewer: Can = {
    manage_flags: false,
    manage_environments: false,
    manage_sdk_connections: false,
    manage_api_keys: false,
    manage_users: false,
    manage_projects: false,
    manage_saved_groups: false,
    manage_attributes: false,
    manage_webhooks: false,
};

const shape = (can: Can) => visibleGroups(can).map(({ name, items }) => [name, items.map((item) => item.name)]);

describe('visibleGroups', () => {
    it('shows an admin every item', () => {
        expect(shape(admin)).toEqual([
            [undefined, ['Dashboard']],
            ['Features', ['Flags', 'Projects', 'Saved groups', 'Attributes']],
            ['Delivery', ['Environments', 'SDK connections', 'API keys', 'Webhooks']],
            ['Admin', ['Users', 'Audit log']],
        ]);
    });

    it('hides Webhooks and Users from a viewer, and keeps Admin for the audit log', () => {
        expect(shape(viewer)).toEqual([
            [undefined, ['Dashboard']],
            ['Features', ['Flags', 'Projects', 'Saved groups', 'Attributes']],
            ['Delivery', ['Environments', 'SDK connections', 'API keys']],
            ['Admin', ['Audit log']],
        ]);
    });
});

describe('currentItem', () => {
    it.each([
        ['/flags', 'Flags'],
        ['/flags?project=checkout&page=2', 'Flags'],
        ['/flags/checkout-redesign/revisions/3', 'Flags'],
        ['/invitations/create', 'Users'],
        ['/dashboard', 'Dashboard'],
    ])('%s is in %s', (url, name) => {
        expect(currentItem(url)?.name).toBe(name);
    });

    it('needs a whole path segment', () => {
        expect(currentItem('/flagship')).toBeUndefined();
    });
});
