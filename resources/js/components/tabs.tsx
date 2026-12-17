import * as Headless from '@headlessui/react';
import clsx from 'clsx';
import { useEffect, useRef } from 'react';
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

/** Scrolls a row of tabs to the current one, which a phone may cut off. The page itself stays put. */
export function useTabInView<T extends HTMLElement>(index: number) {
    const ref = useRef<T>(null);

    useEffect(() => {
        const row = ref.current;
        const tab = row?.children[index] as HTMLElement | undefined;
        if (row && tab) {
            const end = tab.offsetLeft + tab.offsetWidth;
            row.scrollLeft = Math.min(Math.max(row.scrollLeft, end - row.clientWidth), tab.offsetLeft);
        }
    }, [index]);

    return ref;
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
    const index = tabs.findIndex((tab) => tab.value === selected);
    const row = useTabInView<HTMLDivElement>(index);

    return (
        <Headless.TabGroup selectedIndex={index} onChange={(index) => onChange(tabs[index].value)}>
            <div className={clsx(className, 'border-b border-zinc-950/10 dark:border-white/10')}>
                <Headless.TabList
                    ref={row}
                    aria-label={label}
                    className="relative -mb-px flex gap-4 overflow-x-auto [scrollbar-width:none] sm:gap-6"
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
