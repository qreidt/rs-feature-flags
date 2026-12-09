import { Form, Head, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { BackLink } from '@/components/back-link';
import { Button } from '@/components/catalyst/button';
import { Dialog, DialogActions, DialogBody, DialogDescription, DialogTitle } from '@/components/catalyst/dialog';
import { Description, ErrorMessage, Field, FieldGroup, Fieldset, Label } from '@/components/catalyst/fieldset';
import { Heading } from '@/components/catalyst/heading';
import { Input } from '@/components/catalyst/input';
import { Text, TextLink } from '@/components/catalyst/text';
import { Textarea } from '@/components/catalyst/textarea';
import AppLayout from '@/layouts/app-layout';
import type { Project } from '@/types';

function flagCount(count: number) {
    return count === 1 ? '1 flag' : `${count} flags`;
}

function DeleteProject({ project }: { project: Project }) {
    const [open, setOpen] = useState(false);
    const [deleting, setDeleting] = useState(false);
    const flags = project.flags_count ?? 0;

    const destroy = () =>
        router.delete(`/projects/${project.key}`, {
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
                <DialogTitle>Delete {project.name}?</DialogTitle>
                {flags > 0 ? (
                    <>
                        <DialogDescription>Move or delete what uses it first:</DialogDescription>
                        <DialogBody>
                            <ul className="list-disc pl-5">
                                <li>
                                    <Text>
                                        <TextLink href={`/flags?project=${project.key}`}>{flagCount(flags)}</TextLink>
                                    </Text>
                                </li>
                            </ul>
                        </DialogBody>
                        <DialogActions>
                            <Button onClick={() => setOpen(false)}>Close</Button>
                        </DialogActions>
                    </>
                ) : (
                    <>
                        <DialogDescription>This can't be undone.</DialogDescription>
                        <DialogActions>
                            <Button plain onClick={() => setOpen(false)}>
                                Cancel
                            </Button>
                            <Button color="red" disabled={deleting} onClick={destroy}>
                                Delete project
                            </Button>
                        </DialogActions>
                    </>
                )}
            </Dialog>
        </>
    );
}

export default function Edit({ project }: { project: Project }) {
    // Set when a flag joined the project after this page loaded and the server refused the delete.
    const refused = usePage().props.errors.project;

    return (
        <>
            <Head title={`Edit ${project.name}`} />
            <BackLink href="/projects">Projects</BackLink>
            <div className="mt-4 flex flex-wrap items-center justify-between gap-4">
                <Heading>Edit project</Heading>
                <DeleteProject project={project} />
            </div>
            {refused && (
                <div
                    role="alert"
                    className="mt-6 max-w-xl rounded-lg bg-red-50 px-4 py-3 text-sm/6 text-red-700 dark:bg-red-500/10 dark:text-red-400"
                >
                    {refused}
                </div>
            )}
            <Form action={`/projects/${project.key}`} method="put" className="mt-10 max-w-xl">
                {({ errors, processing }) => (
                    <>
                        <Fieldset>
                            <FieldGroup>
                                <Field disabled>
                                    <Label>Key</Label>
                                    <Description>Fixed when the project was created.</Description>
                                    <Input value={project.key} className="font-mono" readOnly />
                                </Field>
                                <Field>
                                    <Label>Name</Label>
                                    <Input
                                        name="name"
                                        defaultValue={project.name}
                                        autoComplete="off"
                                        required
                                        maxLength={100}
                                        invalid={Boolean(errors.name)}
                                    />
                                    {errors.name && <ErrorMessage>{errors.name}</ErrorMessage>}
                                </Field>
                                <Field>
                                    <Label>Description</Label>
                                    <Textarea
                                        name="description"
                                        defaultValue={project.description ?? ''}
                                        rows={3}
                                        invalid={Boolean(errors.description)}
                                    />
                                    {errors.description && <ErrorMessage>{errors.description}</ErrorMessage>}
                                </Field>
                            </FieldGroup>
                        </Fieldset>
                        <div className="mt-10 flex justify-end gap-4">
                            <Button plain href="/projects">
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

Edit.layout = AppLayout;
