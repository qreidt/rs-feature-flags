import { Form, Head } from '@inertiajs/react';
import { BackLink } from '@/components/back-link';
import { Button } from '@/components/catalyst/button';
import { Description, ErrorMessage, Field, FieldGroup, Fieldset, Label } from '@/components/catalyst/fieldset';
import { Heading } from '@/components/catalyst/heading';
import { Input } from '@/components/catalyst/input';
import { Switch, SwitchField } from '@/components/catalyst/switch';
import { Textarea } from '@/components/catalyst/textarea';
import AppLayout from '@/layouts/app-layout';

export default function Create() {
    return (
        <>
            <Head title="Create environment" />
            <BackLink href="/environments">Environments</BackLink>
            <Heading className="mt-4">Create environment</Heading>
            <Form action="/environments" method="post" className="mt-10 max-w-xl">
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
                                    <Label>Description</Label>
                                    <Textarea name="description" rows={3} invalid={Boolean(errors.description)} />
                                    {errors.description && <ErrorMessage>{errors.description}</ErrorMessage>}
                                </Field>
                                <SwitchField>
                                    <Label>Protected</Label>
                                    <Description>Only admins can change flags here.</Description>
                                    <Switch name="protected" />
                                </SwitchField>
                            </FieldGroup>
                        </Fieldset>
                        <div className="mt-10 flex justify-end gap-4">
                            <Button plain href="/environments">
                                Cancel
                            </Button>
                            <Button type="submit" disabled={processing}>
                                Create environment
                            </Button>
                        </div>
                    </>
                )}
            </Form>
        </>
    );
}

Create.layout = AppLayout;
