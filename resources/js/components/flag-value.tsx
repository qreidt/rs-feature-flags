import clsx from 'clsx';
import { ServedValue } from '@/components/rule-sentence';
import type { ValueType } from '@/types';

/** A value a flag serves, on a line of its own. In a sentence it's a `ServedValue`. */
export function FlagValue({ type, value }: { type: ValueType; value: unknown }) {
    switch (type) {
        case 'boolean':
            return (
                <span className="inline-flex items-center gap-2 font-mono text-base/6 font-semibold text-zinc-950 sm:text-sm/6 dark:text-white">
                    <span
                        aria-hidden="true"
                        className={clsx(
                            'size-2 rounded-full',
                            value ? 'bg-green-600 dark:bg-green-400' : 'bg-zinc-400',
                        )}
                    />
                    {String(value)}
                </span>
            );
        case 'json':
            return (
                <pre className="max-h-72 overflow-auto rounded-md bg-zinc-950/5 px-3 py-2 font-mono text-sm/6 text-zinc-950 dark:bg-white/5 dark:text-white">
                    {JSON.stringify(value, null, 2)}
                </pre>
            );
        default:
            return <ServedValue value={value} />;
    }
}
