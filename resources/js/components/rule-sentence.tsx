import type { ReactNode } from 'react';
import { Code, TextLink } from '@/components/catalyst/text';
import type { SentencePart } from '@/lib/targeting-rules';

export function ServedValue({ value }: { value: unknown }) {
    return <Code className="break-all">{JSON.stringify(value)}</Code>;
}

/** Struck through: what a revision takes away. Its color reaches the codes and links inside, which set their own. */
export function Before({ children }: { children: ReactNode }) {
    return (
        <del className="text-red-700 dark:text-red-400 [&_:is(a,code)]:text-red-700 dark:[&_:is(a,code)]:text-red-400">
            {children}
        </del>
    );
}

/** What a revision puts in its place. */
export function After({ children }: { children: ReactNode }) {
    return (
        <ins className="font-semibold text-green-700 no-underline dark:text-green-400 [&_:is(a,code)]:font-semibold [&_:is(a,code)]:text-green-700 dark:[&_:is(a,code)]:text-green-400">
            {children}
        </ins>
    );
}

function Part({ part }: { part: SentencePart }) {
    if (part.code) {
        return <Code>{part.text}</Code>;
    }

    return part.href ? <TextLink href={part.href}>{part.text}</TextLink> : part.text;
}

/** A sentence's parts, with the changed ones as `Before` in an old version or `After` in a new one. */
export function Parts({ parts, changed: Changed }: { parts: SentencePart[]; changed?: typeof Before }) {
    return parts.map((part, index) =>
        part.changed && Changed ? (
            <Changed key={index}>
                <Part part={part} />
            </Changed>
        ) : (
            <Part key={index} part={part} />
        ),
    );
}
