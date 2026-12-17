import { router } from '@inertiajs/react';
import { type ReactNode, useState } from 'react';
import { Button } from '@/components/catalyst/button';
import type { Flag } from '@/types';

type RestoreButtonProps = {
    flag: Flag;
    /** The past published revision to copy into a new draft. */
    number: number;
    disabled?: boolean;
    className?: string;
    'aria-label'?: string;
    'aria-describedby'?: string;
    children: ReactNode;
};

/** Opens a draft with a past revision's state; the server then shows that draft's review. */
export function RestoreButton({ flag, number, disabled, children, ...props }: RestoreButtonProps) {
    const [restoring, setRestoring] = useState(false);

    const restore = () =>
        router.post(
            `/flags/${flag.key}/revisions/${number}/restorations`,
            {},
            {
                onStart: () => setRestoring(true),
                onFinish: () => setRestoring(false),
            },
        );

    return (
        <Button outline {...props} disabled={disabled || restoring} onClick={restore}>
            {children}
        </Button>
    );
}
