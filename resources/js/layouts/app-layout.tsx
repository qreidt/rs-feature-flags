import { ArrowRightStartOnRectangleIcon, ChevronUpIcon } from '@heroicons/react/16/solid';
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
import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { Avatar } from '@/components/catalyst/avatar';
import { Dropdown, DropdownButton, DropdownItem, DropdownLabel, DropdownMenu } from '@/components/catalyst/dropdown';
import { Navbar, NavbarItem, NavbarSection, NavbarSpacer } from '@/components/catalyst/navbar';
import {
    Sidebar,
    SidebarBody,
    SidebarFooter,
    SidebarHeader,
    SidebarItem,
    SidebarLabel,
    SidebarSection,
} from '@/components/catalyst/sidebar';
import { SidebarLayout } from '@/components/catalyst/sidebar-layout';

/** `can` names the ability that shows an item; the rest show to everyone. */
const navigation: { name: string; href: string; icon: typeof HomeIcon; can?: 'manage_users' | 'manage_webhooks' }[] = [
    { name: 'Dashboard', href: '/dashboard', icon: HomeIcon },
    { name: 'Flags', href: '/flags', icon: FlagIcon },
    { name: 'Projects', href: '/projects', icon: FolderIcon },
    { name: 'Saved groups', href: '/saved-groups', icon: UserGroupIcon },
    { name: 'Attributes', href: '/attributes', icon: TagIcon },
    { name: 'Environments', href: '/environments', icon: Square3Stack3DIcon },
    { name: 'SDK connections', href: '/sdk-connections', icon: CodeBracketSquareIcon },
    { name: 'API keys', href: '/api-keys', icon: KeyIcon },
    { name: 'Webhooks', href: '/webhooks', icon: BellAlertIcon, can: 'manage_webhooks' },
    { name: 'Users', href: '/users', icon: UsersIcon, can: 'manage_users' },
    { name: 'Audit log', href: '/audit-log', icon: ClockIcon },
];

function isCurrent(url: string, href: string) {
    const path = url.split('?')[0];

    return path === href || path.startsWith(`${href}/`);
}

function initials(name: string) {
    return name
        .split(/\s+/)
        .filter(Boolean)
        .slice(0, 2)
        .map((word) => word[0])
        .join('')
        .toUpperCase();
}

const avatarColors = 'bg-zinc-900 text-white dark:bg-white dark:text-zinc-900';

function AccountMenu({ anchor }: { anchor: 'top start' | 'bottom end' }) {
    return (
        <DropdownMenu className="min-w-64" anchor={anchor}>
            <DropdownItem href="/logout" method="post">
                <ArrowRightStartOnRectangleIcon />
                <DropdownLabel>Sign out</DropdownLabel>
            </DropdownItem>
        </DropdownMenu>
    );
}

export default function AppLayout({ children }: { children: ReactNode }) {
    const { url, props } = usePage();
    const user = props.auth.user;
    const links = navigation.filter((item) => !item.can || props.auth.can[item.can]);

    return (
        <SidebarLayout
            navbar={
                <Navbar>
                    <NavbarSpacer />
                    {user && (
                        <NavbarSection>
                            <Dropdown>
                                <DropdownButton as={NavbarItem} aria-label="Account menu">
                                    <Avatar initials={initials(user.name)} className={avatarColors} square />
                                </DropdownButton>
                                <AccountMenu anchor="bottom end" />
                            </Dropdown>
                        </NavbarSection>
                    )}
                </Navbar>
            }
            sidebar={
                <Sidebar>
                    <SidebarHeader>
                        <SidebarItem href="/dashboard">
                            <FlagIcon />
                            <SidebarLabel>{props.name}</SidebarLabel>
                        </SidebarItem>
                    </SidebarHeader>

                    <SidebarBody>
                        <SidebarSection>
                            {links.map((item) => (
                                <SidebarItem key={item.href} href={item.href} current={isCurrent(url, item.href)}>
                                    <item.icon />
                                    <SidebarLabel>{item.name}</SidebarLabel>
                                </SidebarItem>
                            ))}
                        </SidebarSection>
                    </SidebarBody>

                    {user && (
                        <SidebarFooter className="max-lg:hidden">
                            <Dropdown>
                                <DropdownButton as={SidebarItem}>
                                    <span className="flex min-w-0 items-center gap-3">
                                        <Avatar
                                            initials={initials(user.name)}
                                            className={`size-10 ${avatarColors}`}
                                            square
                                            alt=""
                                        />
                                        <span className="min-w-0">
                                            <span className="block truncate text-sm/5 font-medium text-zinc-950 dark:text-white">
                                                {user.name}
                                            </span>
                                            <span className="block truncate text-xs/5 font-normal text-zinc-500 dark:text-zinc-400">
                                                {user.email}
                                            </span>
                                        </span>
                                    </span>
                                    <ChevronUpIcon />
                                </DropdownButton>
                                <AccountMenu anchor="top start" />
                            </Dropdown>
                        </SidebarFooter>
                    )}
                </Sidebar>
            }
        >
            {children}
        </SidebarLayout>
    );
}
