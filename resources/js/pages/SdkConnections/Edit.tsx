import { Form, Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { Button } from '@/components/catalyst/button';
import { Dialog, DialogActions, DialogDescription, DialogTitle } from '@/components/catalyst/dialog';
import { Description, ErrorMessage, Field, FieldGroup, Fieldset, Label } from '@/components/catalyst/fieldset';
import { Heading } from '@/components/catalyst/heading';
import { Input } from '@/components/catalyst/input';
import AppLayout from '@/layouts/app-layout';
import { crumbs } from '@/lib/crumbs';
import type { SdkConnection } from '@/types';

function DeleteConnection({ connection }: { connection: SdkConnection }) {
    const [open, setOpen] = useState(false);
    const [deleting, setDeleting] = useState(false);

    const destroy = () =>
        router.delete(`/sdk-connections/${connection.id}`, {
            onStart: () => setDeleting(true),
            onFinish: () => setDeleting(false),
        });

    return (
        <>
            <Button outline onClick={() => setOpen(true)}>
                Delete
            </Button>
            <Dialog open={open} onClose={setOpen}>
                <DialogTitle>Delete {connection.name}?</DialogTitle>
                <DialogDescription>Apps using this key stop getting flags. This can't be undone.</DialogDescription>
                <DialogActions>
                    <Button plain onClick={() => setOpen(false)}>
                        Cancel
                    </Button>
                    <Button color="red" disabled={deleting} onClick={destroy}>
                        Delete connection
                    </Button>
                </DialogActions>
            </Dialog>
        </>
    );
}

export default function Edit({ connection }: { connection: SdkConnection }) {
    const page = `/sdk-connections/${connection.id}`;

    return (
        <>
            <Head title={`Edit ${connection.name}`} />
            <div className="flex flex-wrap items-center justify-between gap-4">
                <Heading>Edit connection</Heading>
                <DeleteConnection connection={connection} />
            </div>
            <Form action={page} method="put" className="mt-10 max-w-xl">
                {({ errors, processing }) => (
                    <>
                        <Fieldset>
                            <FieldGroup>
                                <Field>
                                    <Label>Name</Label>
                                    <Description>
                                        What reads these flags, so you know which key to delete later.
                                    </Description>
                                    <Input
                                        name="name"
                                        defaultValue={connection.name}
                                        autoComplete="off"
                                        required
                                        maxLength={64}
                                        invalid={Boolean(errors.name)}
                                    />
                                    {errors.name && <ErrorMessage>{errors.name}</ErrorMessage>}
                                </Field>
                                <Field disabled>
                                    <Label>Environment</Label>
                                    <Description>Fixed when the connection was created.</Description>
                                    <Input value={connection.environment?.key ?? ''} className="font-mono" readOnly />
                                </Field>
                                <Field disabled>
                                    <Label>Project</Label>
                                    <Description>Fixed when the connection was created.</Description>
                                    <Input value={connection.project?.name ?? 'All projects'} readOnly />
                                </Field>
                                <Field disabled>
                                    <Label>Client key</Label>
                                    <Description>Fixed when the connection was created.</Description>
                                    <Input value={connection.client_key} className="font-mono" readOnly />
                                </Field>
                            </FieldGroup>
                        </Fieldset>
                        <div className="mt-10 flex justify-end gap-4">
                            <Button plain href={page}>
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

Edit.layout = ({ connection }: { connection: SdkConnection }) => [
    AppLayout,
    crumbs({ name: connection.name, href: `/sdk-connections/${connection.id}` }, { name: 'Edit' }),
];
