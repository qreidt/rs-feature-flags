import clsx from 'clsx';
import type React from 'react';
import { Subheading } from '@/components/catalyst/heading';
import { Text } from '@/components/catalyst/text';

export function EmptyState({
    icon: Icon,
    title,
    description,
    action,
    className,
}: {
    icon: React.ElementType;
    title: string;
    description: string;
    action?: React.ReactNode;
    className?: string;
}) {
    return (
        <div
            className={clsx(
                className,
                'flex flex-col items-center rounded-lg border border-dashed border-zinc-950/10 px-6 py-12 text-center dark:border-white/10',
            )}
        >
            <Icon aria-hidden="true" className="size-10 text-zinc-400 dark:text-zinc-500" />
            <Subheading className="mt-4">{title}</Subheading>
            <Text className="mt-1">{description}</Text>
            {action && <div className="mt-6">{action}</div>}
        </div>
    );
}
