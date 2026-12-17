import { Head, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { AttributeForm } from '@/components/attribute-form';
import { Button } from '@/components/catalyst/button';
import { Dialog, DialogActions, DialogDescription, DialogTitle } from '@/components/catalyst/dialog';
import { Heading, Subheading } from '@/components/catalyst/heading';
import { Text } from '@/components/catalyst/text';
import AppLayout from '@/layouts/app-layout';
import { crumbs } from '@/lib/crumbs';
import { describeUse } from '@/lib/attributes';
import type { Attribute, AttributeUse } from '@/types';

function DeleteAttribute({ attribute }: { attribute: Attribute }) {
    const [open, setOpen] = useState(false);
    const [deleting, setDeleting] = useState(false);

    const destroy = () =>
        router.delete(`/attributes/${attribute.key}`, {
            onStart: () => setDeleting(true),
            onFinish: () => {
                setDeleting(false);
                setOpen(false);
            },
        });

    return (
        <>
            <Button outline onClick={() => setOpen(true)}>
                Delete
            </Button>
            <Dialog open={open} onClose={setOpen}>
                <DialogTitle>Delete {attribute.key}?</DialogTitle>
                <DialogDescription>No rule or saved group uses it. This can't be undone.</DialogDescription>
                <DialogActions>
                    <Button plain onClick={() => setOpen(false)}>
                        Cancel
                    </Button>
                    <Button color="red" disabled={deleting} onClick={destroy}>
                        Delete attribute
                    </Button>
                </DialogActions>
            </Dialog>
        </>
    );
}

export default function Edit({ attribute, uses }: { attribute: Attribute; uses: AttributeUse }) {
    const { auth, errors } = usePage().props;
    const canEdit = auth.can.manage_attributes;
    const unused = uses.rules === 0 && uses.groups === 0;
    // Set when a rule started using the attribute after this page loaded and the server refused the delete.
    const refused = errors.attribute;
    const [archiving, setArchiving] = useState(false);

    // The saved values, not the form's, with `archived` flipped.
    const toggleArchived = () =>
        router.put(
            `/attributes/${attribute.key}`,
            {
                description: attribute.description ?? '',
                enum_values: attribute.enum_values.join('\n'),
                identifier: attribute.identifier,
                archived: !attribute.archived,
            },
            { onStart: () => setArchiving(true), onFinish: () => setArchiving(false) },
        );

    return (
        <>
            <Head title={canEdit ? `Edit ${attribute.key}` : attribute.key} />
            <div className="flex flex-wrap items-center justify-between gap-4">
                <Heading>{canEdit ? 'Edit attribute' : attribute.key}</Heading>
                {canEdit && (
                    <div className="flex gap-3">
                        <Button outline disabled={archiving} onClick={toggleArchived}>
                            {attribute.archived ? 'Unarchive' : 'Archive'}
                        </Button>
                        {unused && <DeleteAttribute attribute={attribute} />}
                    </div>
                )}
            </div>
            {attribute.archived && (
                <Text className="mt-4 max-w-xl">
                    Archived. The rule form leaves it out, and rules that already use it keep working.
                </Text>
            )}
            {refused && (
                <div
                    role="alert"
                    className="mt-6 max-w-xl rounded-lg bg-red-50 px-4 py-3 text-sm/6 text-red-700 dark:bg-red-500/10 dark:text-red-400"
                >
                    {refused}
                </div>
            )}
            <AttributeForm
                attribute={attribute}
                action={`/attributes/${attribute.key}`}
                method="put"
                submitLabel="Save changes"
                readOnly={!canEdit}
            />
            <section className="mt-14 max-w-xl">
                <Subheading>Used by</Subheading>
                <Text>
                    {unused
                        ? 'No live or draft rule and no saved group uses it.'
                        : `${describeUse(uses)}, counting live and draft rules.${canEdit ? ' Archive it rather than delete it.' : ''}`}
                </Text>
            </section>
        </>
    );
}

Edit.layout = ({ attribute }: { attribute: Attribute }) => [AppLayout, crumbs({ name: attribute.key, mono: true })];
