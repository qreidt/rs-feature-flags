import { Form, Head } from '@inertiajs/react';
import { BackLink } from '@/components/back-link';
import { Button } from '@/components/catalyst/button';
import { Description, ErrorMessage, Field, FieldGroup, Fieldset, Label } from '@/components/catalyst/fieldset';
import { Heading } from '@/components/catalyst/heading';
import { Input } from '@/components/catalyst/input';
import { Textarea } from '@/components/catalyst/textarea';
import AppLayout from '@/layouts/app-layout';

export default function Create() {
    return (
        <>
            <Head title="Create project" />
            <BackLink href="/projects">Projects</BackLink>
            <Heading className="mt-4">Create project</Heading>
            <Form action="/projects" method="post" className="mt-10 max-w-xl">
                {({ errors, processing }) => (
                    <>
                        <Fieldset>
                            <FieldGroup>
                                <Field>
                                    <Label>Key</Label>
                                    <Description>
                                        Lowercase letters, digits, dashes, underscores and dots, starting with a letter.
                                        It can't change later.
                                    </Description>
                                    <Input
                                        name="key"
                                        className="font-mono"
                                        autoComplete="off"
                                        autoFocus
                                        required
                                        maxLength={64}
                                        invalid={Boolean(errors.key)}
                                    />
                                    {errors.key && <ErrorMessage>{errors.key}</ErrorMessage>}
                                </Field>
                                <Field>
                                    <Label>Name</Label>
                                    <Input
                                        name="name"
                                        autoComplete="off"
                                        required
                                        maxLength={100}
                                        invalid={Boolean(errors.name)}
                                    />
                                    {errors.name && <ErrorMessage>{errors.name}</ErrorMessage>}
                                </Field>
                                <Field>
                                    <Label>Description</Label>
                                    <Textarea name="description" rows={3} invalid={Boolean(errors.description)} />
                                    {errors.description && <ErrorMessage>{errors.description}</ErrorMessage>}
                                </Field>
                            </FieldGroup>
                        </Fieldset>
                        <div className="mt-10 flex justify-end gap-4">
                            <Button plain href="/projects">
                                Cancel
                            </Button>
                            <Button type="submit" disabled={processing}>
                                Create project
                            </Button>
                        </div>
                    </>
                )}
            </Form>
        </>
    );
}

Create.layout = AppLayout;
