import clsx from 'clsx';
import { Link } from '@/components/catalyst/link';

export type LinkTab = {
    name: string;
    href: string;
    current: boolean;
    count?: number;
};

/** Tabs that are pages of their own, so they're links in a `nav` and not an ARIA tablist. */
export function LinkTabs({ label, tabs, className }: { label: string; tabs: LinkTab[]; className?: string }) {
    return (
        <nav aria-label={label} className={clsx(className, 'border-b border-zinc-950/10 dark:border-white/10')}>
            <ul className="-mb-px flex gap-6">
                {tabs.map(({ name, href, current, count }) => (
                    <li key={href}>
                        <Link
                            href={href}
                            aria-current={current ? 'page' : undefined}
                            className={clsx(
                                'flex items-center gap-2 border-b-2 py-3 text-sm/5 font-medium',
                                current
                                    ? 'border-zinc-950 text-zinc-950 dark:border-white dark:text-white'
                                    : 'border-transparent text-zinc-500 data-hover:border-zinc-950/20 data-hover:text-zinc-950 dark:text-zinc-400 dark:data-hover:border-white/20 dark:data-hover:text-white',
                            )}
                        >
                            {name}
                            {count !== undefined && (
                                <span className="rounded-md bg-zinc-950/5 px-1.5 text-xs/5 text-zinc-600 tabular-nums dark:bg-white/10 dark:text-zinc-300">
                                    {count}
                                </span>
                            )}
                        </Link>
                    </li>
                ))}
            </ul>
        </nav>
    );
}
