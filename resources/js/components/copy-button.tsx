import { CheckIcon, ClipboardDocumentIcon, XMarkIcon } from '@heroicons/react/16/solid';
import { useEffect, useState } from 'react';
import { Button } from '@/components/catalyst/button';

type Outcome = 'copied' | 'failed';

/**
 * Copies `text` to the clipboard, then says how it went for two seconds. Browsers refuse the
 * clipboard outside HTTPS and localhost, or when a permission is denied, so failing is shown too.
 */
export function CopyButton({ text, className }: { text: string; className?: string }) {
    const [outcome, setOutcome] = useState<Outcome | null>(null);

    useEffect(() => {
        if (!outcome) {
            return;
        }
        const timeout = setTimeout(() => setOutcome(null), 2000);

        return () => clearTimeout(timeout);
    }, [outcome]);

    function copy() {
        navigator.clipboard.writeText(text).then(
            () => setOutcome('copied'),
            () => setOutcome('failed'),
        );
    }

    return (
        <Button plain type="button" onClick={copy} className={className}>
            {outcome === 'copied' && <CheckIcon data-slot="icon" />}
            {outcome === 'failed' && <XMarkIcon data-slot="icon" />}
            {outcome === null && <ClipboardDocumentIcon data-slot="icon" />}
            {outcome === 'copied' ? 'Copied' : outcome === 'failed' ? "Couldn't copy" : 'Copy'}
        </Button>
    );
}
