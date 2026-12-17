import clsx from 'clsx';
import { Badge } from '@/components/catalyst/badge';
import { Link } from '@/components/catalyst/link';
import { tabClass, useTabInView } from '@/components/tabs';

export type LinkTab = {
    name: string;
    href: string;
    current: boolean;
    count?: number;
    /** Draws the count in amber, for something that waits on someone. */
    pending?: boolean;
};

/** Tabs that are pages of their own, so they're links in a `nav` and not an ARIA tablist. */
export function LinkTabs({ label, tabs, className }: { label: string; tabs: LinkTab[]; className?: string }) {
    const row = useTabInView<HTMLUListElement>(tabs.findIndex((tab) => tab.current));

    return (
        <nav aria-label={label} className={clsx(className, 'border-b border-zinc-950/10 dark:border-white/10')}>
            <ul ref={row} className="relative -mb-px flex gap-4 overflow-x-auto [scrollbar-width:none] sm:gap-6">
                {tabs.map(({ name, href, current, count, pending }) => (
                    <li key={href} className="shrink-0">
                        <Link href={href} aria-current={current ? 'page' : undefined} className={tabClass(current)}>
                            {name}
                            {count !== undefined && (
                                <Badge color={pending ? 'amber' : 'zinc'} className="tabular-nums">
                                    {count}
                                </Badge>
                            )}
                        </Link>
                    </li>
                ))}
            </ul>
        </nav>
    );
}
