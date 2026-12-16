import { ArrowRightStartOnRectangleIcon, ChevronUpIcon } from '@heroicons/react/16/solid';
import { FlagIcon } from '@heroicons/react/20/solid';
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
    SidebarHeading,
    SidebarItem,
    SidebarLabel,
    SidebarSection,
} from '@/components/catalyst/sidebar';
import { SidebarLayout } from '@/components/catalyst/sidebar-layout';
import { currentItem, visibleGroups } from '@/lib/navigation';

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
    const current = currentItem(url);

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
                        {visibleGroups(props.auth.can).map((group) => (
                            <SidebarSection key={group.name ?? 'top'}>
                                {group.name && <SidebarHeading>{group.name}</SidebarHeading>}
                                {group.items.map((item) => (
                                    <SidebarItem key={item.href} href={item.href} current={item.href === current?.href}>
                                        <item.icon />
                                        <SidebarLabel>{item.name}</SidebarLabel>
                                    </SidebarItem>
                                ))}
                            </SidebarSection>
                        ))}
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
