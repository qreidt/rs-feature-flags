import {
    BellAlertIcon,
    ClockIcon,
    CodeBracketSquareIcon,
    FlagIcon,
    FolderIcon,
    HomeIcon,
    KeyIcon,
    Square3Stack3DIcon,
    TagIcon,
    UserGroupIcon,
    UsersIcon,
} from '@heroicons/react/20/solid';
import type { Can } from '@/types';

export type NavigationItem = {
    name: string;
    href: string;
    icon: typeof HomeIcon;
    /** The ability that shows the item; without one it shows to everyone. */
    can?: keyof Can;
    /** Another path that belongs to the item. */
    also?: string;
};

export type NavigationGroup = { name?: string; items: NavigationItem[] };

const navigation: NavigationGroup[] = [
    { items: [{ name: 'Dashboard', href: '/dashboard', icon: HomeIcon }] },
    {
        name: 'Features',
        items: [
            { name: 'Flags', href: '/flags', icon: FlagIcon },
            { name: 'Projects', href: '/projects', icon: FolderIcon },
            { name: 'Saved groups', href: '/saved-groups', icon: UserGroupIcon },
            { name: 'Attributes', href: '/attributes', icon: TagIcon },
        ],
    },
    {
        name: 'Delivery',
        items: [
            { name: 'Environments', href: '/environments', icon: Square3Stack3DIcon },
            { name: 'SDK connections', href: '/sdk-connections', icon: CodeBracketSquareIcon },
            { name: 'API keys', href: '/api-keys', icon: KeyIcon },
            { name: 'Webhooks', href: '/webhooks', icon: BellAlertIcon, can: 'manage_webhooks' },
        ],
    },
    {
        name: 'Admin',
        items: [
            { name: 'Users', href: '/users', icon: UsersIcon, can: 'manage_users', also: '/invitations' },
            { name: 'Audit log', href: '/audit-log', icon: ClockIcon },
        ],
    },
];

/** The groups with the items a user can see, without the groups that leaves empty. */
export function visibleGroups(can: Can): NavigationGroup[] {
    return navigation
        .map((group) => ({ ...group, items: group.items.filter((item) => !item.can || can[item.can]) }))
        .filter((group) => group.items.length > 0);
}

/** The item a URL belongs to. */
export function currentItem(url: string): NavigationItem | undefined {
    const path = url.split('?')[0];
    const isUnder = (href: string) => path === href || path.startsWith(`${href}/`);

    return navigation
        .flatMap((group) => group.items)
        .find((item) => isUnder(item.href) || (item.also !== undefined && isUnder(item.also)));
}
