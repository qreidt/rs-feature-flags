import { Form, router } from '@inertiajs/react';
import { useState } from 'react';
import { Button } from '@/components/catalyst/button';
import { Dialog, DialogActions, DialogBody, DialogDescription, DialogTitle } from '@/components/catalyst/dialog';
import { Select } from '@/components/catalyst/select';
import { DefaultValueInput } from '@/components/default-value-input';
import { FlagValue } from '@/components/flag-value';
import { defaultValueText } from '@/lib/default-value';
import type { Flag } from '@/types';

type DefaultValueControlProps = {
    flag: Flag;
    /** The shown revision's, which the flag's own isn't while a draft is open. */
    value: unknown;
};

function DefaultValueDialog({ flag, value }: DefaultValueControlProps) {
    const [open, setOpen] = useState(false);

    return (
        <>
            <Button outline aria-label="Edit default value" onClick={() => setOpen(true)}>
                Edit
            </Button>
            <Dialog open={open} onClose={setOpen}>
                <DialogTitle>Edit default value</DialogTitle>
                <DialogDescription>
                    It goes to the flag's draft. Apps keep the live value until the draft is published.
                </DialogDescription>
                <Form
                    action={`/flags/${flag.key}/default-value`}
                    method="put"
                    options={{ preserveScroll: true, preserveState: true }}
                    onSuccess={() => setOpen(false)}
                >
                    {({ errors, processing }) => (
                        <>
                            <DialogBody>
                                <DefaultValueInput
                                    type={flag.value_type}
                                    start={defaultValueText(flag.value_type, value)}
                                    error={errors.default_value}
                                />
                            </DialogBody>
                            <DialogActions>
                                <Button plain onClick={() => setOpen(false)}>
                                    Cancel
                                </Button>
                                <Button type="submit" disabled={processing}>
                                    Save to draft
                                </Button>
                            </DialogActions>
                        </>
                    )}
                </Form>
            </Dialog>
        </>
    );
}

/** The default value for those who change flags. Each change goes to the flag's draft. */
export function DefaultValueControl({ flag, value }: DefaultValueControlProps) {
    if (flag.value_type !== 'boolean') {
        return (
            <div className="flex flex-wrap items-center gap-3">
                <FlagValue type={flag.value_type} value={value} />
                <DefaultValueDialog flag={flag} value={value} />
            </div>
        );
    }

    return (
        <Select
            aria-label="Default value"
            className="min-w-28 font-mono"
            value={String(value)}
            onChange={({ target }) =>
                router.put(
                    `/flags/${flag.key}/default-value`,
                    { default_value: target.value },
                    { preserveScroll: true },
                )
            }
        >
            <option value="false">false</option>
            <option value="true">true</option>
        </Select>
    );
}
