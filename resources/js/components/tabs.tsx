import * as Headless from '@headlessui/react';
import clsx from 'clsx';
import { Badge } from '@/components/catalyst/badge';

/** How a tab looks, wherever it leads. Outlines go inside, or a scrolling row would cut them off. */
export function tabClass(current: boolean) {
    return clsx(
        'flex h-full items-center gap-2 border-b-2 py-3 text-sm/5 font-medium whitespace-nowrap -outline-offset-2',
        current
            ? 'border-zinc-950 text-zinc-950 dark:border-white dark:text-white'
            : 'border-transparent text-zinc-500 data-hover:border-zinc-950/20 data-hover:text-zinc-950 dark:text-zinc-400 dark:data-hover:border-white/20 dark:data-hover:text-white',
    );
}

type Tab<T> = { value: T; name: string; count?: number };

type TabsProps<T> = {
    label: string;
    tabs: Tab<T>[];
    selected: T;
    onChange: (value: T) => void;
    /** For names that are keys, as the rest of the app writes them. */
    mono?: boolean;
    className?: string;
    /** What the tabs switch, as `TabPanels` with a panel per tab. */
    children?: React.ReactNode;
};

/** Tabs that switch part of a page in place. Tabs that are pages of their own are `LinkTabs`. */
export function Tabs<T>({ label, tabs, selected, onChange, mono, className, children }: TabsProps<T>) {
    return (
        <Headless.TabGroup
            selectedIndex={tabs.findIndex((tab) => tab.value === selected)}
            onChange={(index) => onChange(tabs[index].value)}
        >
            <div className={clsx(className, 'border-b border-zinc-950/10 dark:border-white/10')}>
                <Headless.TabList
                    aria-label={label}
                    className="-mb-px flex gap-4 overflow-x-auto [scrollbar-width:none] sm:gap-6"
                >
                    {tabs.map(({ value, name, count }) => (
                        <Headless.Tab
                            key={name}
                            className={clsx('shrink-0', mono && 'font-mono', tabClass(value === selected))}
                        >
                            {name}
                            {count !== undefined && <Badge className="font-sans tabular-nums">{count}</Badge>}
                        </Headless.Tab>
                    ))}
                </Headless.TabList>
            </div>
            {children}
        </Headless.TabGroup>
    );
}

export { TabPanel, TabPanels } from '@headlessui/react';
