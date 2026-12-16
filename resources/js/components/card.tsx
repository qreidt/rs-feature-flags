import clsx from 'clsx';
import type React from 'react';
import { Table } from '@/components/catalyst/table';

/** Sets the kit's gutter, so a table with `bleed` inside it runs to the card's edges. */
export function Card({ className, ...props }: React.ComponentPropsWithoutRef<'div'>) {
    return (
        <div
            {...props}
            className={clsx(
                className,
                'rounded-lg bg-white px-(--gutter) ring-1 ring-zinc-950/10 [--gutter:--spacing(4)] sm:[--gutter:--spacing(5)] dark:bg-white/2.5 dark:ring-white/10',
            )}
        />
    );
}

/** A table that fills its card and scrolls sideways inside it. */
export function TableCard({ className, children }: { className?: string; children: React.ReactNode }) {
    return (
        // relative keeps sr-only column headers inside the card on narrow screens
        <Card className={clsx(className, 'relative overflow-hidden')}>
            <Table bleed className="[&_tbody>tr:last-child>td]:border-b-0">
                {children}
            </Table>
        </Card>
    );
}
