import { Form, Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { Button } from '@/components/catalyst/button';
import { Dialog, DialogActions, DialogDescription, DialogTitle } from '@/components/catalyst/dialog';
import { Description, ErrorMessage, Field, FieldGroup, Fieldset, Label } from '@/components/catalyst/fieldset';
import { Heading } from '@/components/catalyst/heading';
import { Input } from '@/components/catalyst/input';
import { Switch, SwitchField } from '@/components/catalyst/switch';
import { Textarea } from '@/components/catalyst/textarea';
import AppLayout from '@/layouts/app-layout';
import { crumbs } from '@/lib/crumbs';
import type { Environment } from '@/types';

function DeleteEnvironment({ environment }: { environment: Environment }) {
    const [open, setOpen] = useState(false);
    const [deleting, setDeleting] = useState(false);

    const destroy = () =>
        router.delete(`/environments/${environment.key}`, {
            onStart: () => setDeleting(true),
            onFinish: () => setDeleting(false),
        });

    return (
        <>
            <Button outline onClick={() => setOpen(true)}>
                Delete
            </Button>
            <Dialog open={open} onClose={setOpen}>
                <DialogTitle>
                    Delete <span className="font-mono">{environment.key}</span>?
                </DialogTitle>
                <DialogDescription>
                    Every flag's on or off state in this environment goes with it. This can't be undone.
                </DialogDescription>
                <DialogActions>
                    <Button plain onClick={() => setOpen(false)}>
                        Cancel
                    </Button>
                    <Button color="red" disabled={deleting} onClick={destroy}>
                        Delete environment
                    </Button>
                </DialogActions>
            </Dialog>
        </>
    );
}

export default function Edit({ environment }: { environment: Environment }) {
    return (
        <>
            <Head title={`Edit ${environment.key}`} />
            <div className="flex flex-wrap items-center justify-between gap-4">
                <Heading>Edit environment</Heading>
                <DeleteEnvironment environment={environment} />
            </div>
            <Form action={`/environments/${environment.key}`} method="put" className="mt-10 max-w-xl">
                {({ errors, processing }) => (
                    <>
                        <Fieldset>
                            <FieldGroup>
                                <Field disabled>
                                    <Label>Key</Label>
                                    <Description>Fixed when the environment was created.</Description>
                                    <Input value={environment.key} className="font-mono" readOnly />
                                </Field>
                                <Field>
                                    <Label>Description</Label>
                                    <Textarea
                                        name="description"
                                        defaultValue={environment.description ?? ''}
                                        rows={3}
                                        invalid={Boolean(errors.description)}
                                    />
                                    {errors.description && <ErrorMessage>{errors.description}</ErrorMessage>}
                                </Field>
                                <SwitchField>
                                    <Label>Protected</Label>
                                    <Description>Only admins can change flags here.</Description>
                                    <Switch name="protected" defaultChecked={environment.protected} />
                                </SwitchField>
                            </FieldGroup>
                        </Fieldset>
                        <div className="mt-10 flex justify-end gap-4">
                            <Button plain href="/environments">
                                Cancel
                            </Button>
                            <Button type="submit" disabled={processing}>
                                Save changes
                            </Button>
                        </div>
                    </>
                )}
            </Form>
        </>
    );
}

Edit.layout = ({ environment }: { environment: Environment }) => [
    AppLayout,
    crumbs({ name: environment.key, mono: true }),
];
