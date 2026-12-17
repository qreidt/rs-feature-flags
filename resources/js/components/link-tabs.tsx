import clsx from 'clsx';
import { Badge } from '@/components/catalyst/badge';
import { Link } from '@/components/catalyst/link';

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
    return (
        <nav aria-label={label} className={clsx(className, 'border-b border-zinc-950/10 dark:border-white/10')}>
            <ul className="-mb-px flex gap-4 overflow-x-auto [scrollbar-width:none] sm:gap-6">
                {tabs.map(({ name, href, current, count, pending }) => (
                    <li key={href} className="shrink-0">
                        <Link
                            href={href}
                            aria-current={current ? 'page' : undefined}
                            className={clsx(
                                // The outline goes inside, or the scrolling list would cut it off.
                                'flex h-full items-center gap-2 border-b-2 py-3 text-sm/5 font-medium whitespace-nowrap -outline-offset-2',
                                current
                                    ? 'border-zinc-950 text-zinc-950 dark:border-white dark:text-white'
                                    : 'border-transparent text-zinc-500 data-hover:border-zinc-950/20 data-hover:text-zinc-950 dark:text-zinc-400 dark:data-hover:border-white/20 dark:data-hover:text-white',
                            )}
                        >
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
