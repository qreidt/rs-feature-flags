import { ArrowRightStartOnRectangleIcon, ChevronDownIcon } from '@heroicons/react/16/solid';
import { FlagIcon } from '@heroicons/react/20/solid';
import { usePage } from '@inertiajs/react';
import clsx from 'clsx';
import type { ReactNode } from 'react';
import { Breadcrumbs } from '@/components/breadcrumbs';
import { Avatar } from '@/components/catalyst/avatar';
import {
    Dropdown,
    DropdownButton,
    DropdownDivider,
    DropdownHeader,
    DropdownItem,
    DropdownLabel,
    DropdownMenu,
} from '@/components/catalyst/dropdown';
import { NavbarItem, NavbarLabel } from '@/components/catalyst/navbar';
import {
    Sidebar,
    SidebarBody,
    SidebarHeader,
    SidebarHeading,
    SidebarItem,
    SidebarLabel,
    SidebarSection,
} from '@/components/catalyst/sidebar';
import { AppFrame } from '@/layouts/app-frame';
import type { Crumb } from '@/lib/crumbs';
import { currentItem, visibleGroups } from '@/lib/navigation';
import type { User } from '@/types';

function initials(name: string) {
    return name
        .split(/\s+/)
        .filter(Boolean)
        .slice(0, 2)
        .map((word) => word[0])
        .join('')
        .toUpperCase();
}

function AccountMenu({ user }: { user: User }) {
    return (
        <Dropdown>
            <DropdownButton as={NavbarItem} className="-mr-2 shrink-0" aria-label={`${user.name}, account menu`}>
                <Avatar
                    initials={initials(user.name)}
                    className="bg-zinc-900 text-white dark:bg-white dark:text-zinc-900"
                    square
                />
                <NavbarLabel className="max-w-48 max-sm:hidden">{user.name}</NavbarLabel>
                <ChevronDownIcon className="max-sm:hidden" />
            </DropdownButton>
            <DropdownMenu className="min-w-64" anchor="bottom end">
                <DropdownHeader>
                    <div className="truncate text-sm/5 font-medium text-zinc-950 dark:text-white">{user.name}</div>
                    <div className="truncate text-xs/5 text-zinc-500 dark:text-zinc-400">{user.email}</div>
                </DropdownHeader>
                <DropdownDivider />
                <DropdownItem href="/logout" method="post">
                    <ArrowRightStartOnRectangleIcon />
                    <DropdownLabel>Sign out</DropdownLabel>
                </DropdownItem>
            </DropdownMenu>
        </Dropdown>
    );
}

export default function AppLayout({ crumbs = [], children }: { crumbs?: Crumb[]; children: ReactNode }) {
    const { url, props } = usePage();
    const user = props.auth.user;
    const current = currentItem(url);

    return (
        <AppFrame
            sidebar={
                <Sidebar aria-label="Main">
                    <SidebarHeader className="lg:h-14 lg:justify-center lg:py-0">
                        <SidebarItem href="/dashboard">
                            <FlagIcon />
                            <SidebarLabel>{props.name}</SidebarLabel>
                        </SidebarItem>
                    </SidebarHeader>
                    <SidebarBody>
                        {visibleGroups(props.auth.can).map((group) => (
                            <SidebarSection key={group.name ?? 'top'}>
                                {group.name && <SidebarHeading>{group.name}</SidebarHeading>}
                                {group.items.map((item) => {
                                    const isCurrent = item === current;

                                    return (
                                        <SidebarItem
                                            key={item.href}
                                            href={item.href}
                                            current={isCurrent}
                                            className={clsx(isCurrent && 'rounded-lg bg-zinc-950/5 dark:bg-white/5')}
                                        >
                                            <item.icon />
                                            <SidebarLabel>{item.name}</SidebarLabel>
                                        </SidebarItem>
                                    );
                                })}
                            </SidebarSection>
                        ))}
                    </SidebarBody>
                </Sidebar>
            }
            topBar={
                <>
                    <div className="min-w-0 flex-1">
                        <Breadcrumbs crumbs={current ? [current, ...crumbs] : crumbs} />
                    </div>
                    {user && <AccountMenu user={user} />}
                </>
            }
        >
            {children}
        </AppFrame>
    );
}
