import { Code, TextLink } from '@/components/catalyst/text';
import type { EventPart } from '@/lib/audit-events';

/** An event's sentence, its subject linked when it still exists. */
export function EventSentence({ parts, href }: { parts: EventPart[]; href?: string }) {
    return (
        <>
            {parts.map((part, index) => {
                const text = part.code ? <Code>{part.text}</Code> : part.text;

                return part.subject && href ? (
                    <TextLink key={index} href={href}>
                        {text}
                    </TextLink>
                ) : (
                    <span key={index}>{text}</span>
                );
            })}
        </>
    );
}
