import { ChevronLeftIcon } from '@heroicons/react/16/solid';
import type React from 'react';
import { Link } from '@/components/catalyst/link';

export function BackLink({ href, children }: { href: string; children: React.ReactNode }) {
    return (
        <Link href={href} className="inline-flex items-center gap-2 text-sm/6 text-zinc-500 dark:text-zinc-400">
            <ChevronLeftIcon className="size-4 fill-zinc-400 dark:fill-zinc-500" />
            {children}
        </Link>
    );
}
