import { CheckIcon, ClipboardDocumentIcon } from '@heroicons/react/16/solid';
import { useEffect, useState } from 'react';
import { Button } from '@/components/catalyst/button';

/** Copies `text` to the clipboard, then reads "Copied" for two seconds. */
export function CopyButton({ text, className }: { text: string; className?: string }) {
    const [copied, setCopied] = useState(false);

    useEffect(() => {
        if (!copied) {
            return;
        }
        const timeout = setTimeout(() => setCopied(false), 2000);

        return () => clearTimeout(timeout);
    }, [copied]);

    function copy() {
        void navigator.clipboard.writeText(text).then(() => setCopied(true));
    }

    return (
        <Button plain type="button" onClick={copy} className={className}>
            {copied ? <CheckIcon data-slot="icon" /> : <ClipboardDocumentIcon data-slot="icon" />}
            {copied ? 'Copied' : 'Copy'}
        </Button>
    );
}
