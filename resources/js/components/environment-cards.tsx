import clsx from 'clsx';
import { Badge } from '@/components/catalyst/badge';
import { Link } from '@/components/catalyst/link';
import { compact, healthLabel } from '@/lib/dashboard';
import type { EnvironmentHealth, EnvironmentSummary } from '@/types';

const healthColors: Record<EnvironmentHealth, 'red' | 'amber' | 'zinc' | 'green'> = {
    failing: 'red',
    quiet: 'amber',
    no_readers: 'zinc',
    healthy: 'green',
};

type EnvironmentCardsProps = {
    environments: EnvironmentSummary[];
    /** The key of the environment shown. */
    current: string;
    totalFlags: number;
    href: (environment: EnvironmentSummary) => string;
};

/** Picks the dashboard's environment. Each card is a page of its own, so it's a link, not a tab. */
export function EnvironmentCards({ environments, current, totalFlags, href }: EnvironmentCardsProps) {
    return (
        <nav aria-label="Environments">
            <ul className="grid grid-cols-[repeat(auto-fit,minmax(min(100%,15rem),1fr))] gap-4">
                {environments.map((environment) => {
                    const selected = environment.key === current;

                    return (
                        <li key={environment.key}>
                            <Link
                                href={href(environment)}
                                aria-current={selected ? 'page' : undefined}
                                preserveScroll
                                className={clsx(
                                    'flex flex-col gap-2 rounded-lg bg-white px-4 py-3.5 ring-inset dark:bg-white/2.5',
                                    selected
                                        ? 'ring-2 ring-zinc-950 dark:ring-white'
                                        : 'ring-1 ring-zinc-950/10 hover:ring-zinc-950/20 dark:ring-white/10 dark:hover:ring-white/20',
                                )}
                            >
                                <span className="flex items-center justify-between gap-2">
                                    <span className="truncate font-mono text-base/6 font-semibold text-zinc-950 sm:text-sm/6 dark:text-white">
                                        {environment.key}
                                    </span>
                                    <span className="flex shrink-0 gap-1.5">
                                        <Badge color={healthColors[environment.health]}>
                                            {healthLabel(environment.health)}
                                        </Badge>
                                        {environment.protected && <Badge>Protected</Badge>}
                                    </span>
                                </span>
                                <span className="flex flex-wrap gap-x-5 gap-y-1 text-sm/5 text-zinc-500 dark:text-zinc-400">
                                    <span>
                                        <span className="text-lg/6 font-semibold text-zinc-950 tabular-nums dark:text-white">
                                            {environment.flags_on}
                                        </span>{' '}
                                        of {totalFlags} on
                                    </span>
                                    <span>
                                        <span className="text-lg/6 font-semibold text-zinc-950 tabular-nums dark:text-white">
                                            {compact(environment.requests_24h)}
                                        </span>{' '}
                                        requests in 24h
                                    </span>
                                </span>
                            </Link>
                        </li>
                    );
                })}
            </ul>
        </nav>
    );
}
