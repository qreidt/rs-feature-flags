import { router } from '@inertiajs/react';
import { useState } from 'react';
import { Button } from '@/components/catalyst/button';
import { Dialog, DialogActions, DialogDescription, DialogTitle } from '@/components/catalyst/dialog';
import type { Flag, OpenDraft } from '@/types';

type DiscardDraftProps = {
    flag: Flag;
    draft: OpenDraft;
    /** The live revision's number, which apps keep. */
    live: number;
    /** The button's. */
    className?: string;
};

function droppedSentence(changes: number): string {
    if (changes === 0) {
        return 'It holds no changes.';
    }

    return changes === 1 ? 'Its one change is dropped.' : `Its ${changes} changes are dropped.`;
}

/** Discard, behind a dialog: the draft stays in the history, and apps keep the live revision. */
export function DiscardDraft({ flag, draft, live, className }: DiscardDraftProps) {
    const [open, setOpen] = useState(false);
    const [discarding, setDiscarding] = useState(false);

    const discard = () =>
        router.delete(`/flags/${flag.key}/revisions/${draft.number}`, {
            onStart: () => setDiscarding(true),
            onFinish: () => setDiscarding(false),
        });

    return (
        <>
            <Button plain className={className} onClick={() => setOpen(true)}>
                Discard draft
            </Button>
            <Dialog open={open} onClose={setOpen}>
                <DialogTitle>Discard revision {draft.number}?</DialogTitle>
                <DialogDescription>
                    {droppedSentence(draft.changes)} Apps keep revision {live}. The draft stays in the history as
                    Discarded.
                </DialogDescription>
                <DialogActions>
                    <Button plain onClick={() => setOpen(false)}>
                        Cancel
                    </Button>
                    <Button color="red" disabled={discarding} onClick={discard}>
                        Discard
                    </Button>
                </DialogActions>
            </Dialog>
        </>
    );
}
