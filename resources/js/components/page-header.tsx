import type { ReactNode } from 'react';
import { Heading } from '@/components/catalyst/heading';
import { Text } from '@/components/catalyst/text';

export function PageHeader({
    title,
    description,
    action,
}: {
    title: string;
    /** One line on what the page is for. */
    description?: string;
    action?: ReactNode;
}) {
    return (
        <div className="flex flex-wrap items-center justify-between gap-4">
            <div>
                <Heading>{title}</Heading>
                {description && <Text>{description}</Text>}
            </div>
            {action}
        </div>
    );
}
