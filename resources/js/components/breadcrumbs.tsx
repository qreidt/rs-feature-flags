import { ChevronRightIcon } from '@heroicons/react/16/solid';
import clsx from 'clsx';
import { Link } from '@/components/catalyst/link';
import type { Crumb } from '@/lib/crumbs';

/** A phone has room for the page and its parent only. */
export function Breadcrumbs({ crumbs }: { crumbs: Crumb[] }) {
    return (
        <nav aria-label="Breadcrumb" className="min-w-0">
            <ol className="flex min-w-0 items-center gap-2 text-sm/5 font-medium">
                {crumbs.map(({ name, href, mono }, index) => {
                    const className = clsx('truncate', mono && 'font-mono');
                    const fromEnd = crumbs.length - 1 - index;

                    return (
                        <li
                            key={index}
                            className={clsx('flex min-w-0 items-center gap-2', fromEnd > 1 && 'max-sm:hidden')}
                        >
                            {index > 0 && (
                                <ChevronRightIcon
                                    aria-hidden="true"
                                    className={clsx(
                                        'size-4 shrink-0 fill-zinc-400 dark:fill-zinc-500',
                                        fromEnd === 1 && 'max-sm:hidden',
                                    )}
                                />
                            )}
                            {href !== undefined && fromEnd > 0 ? (
                                <Link
                                    href={href}
                                    className={clsx(
                                        className,
                                        'text-zinc-500 data-hover:text-zinc-950 dark:text-zinc-400 dark:data-hover:text-white',
                                    )}
                                >
                                    {name}
                                </Link>
                            ) : (
                                <span aria-current="page" className={clsx(className, 'text-zinc-950 dark:text-white')}>
                                    {name}
                                </span>
                            )}
                        </li>
                    );
                })}
            </ol>
        </nav>
    );
}
