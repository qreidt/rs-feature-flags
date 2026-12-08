import { Form, Head } from '@inertiajs/react';
import { BackLink } from '@/components/back-link';
import { Button } from '@/components/catalyst/button';
import { Description, ErrorMessage, Field, FieldGroup, Fieldset, Label } from '@/components/catalyst/fieldset';
import { Heading } from '@/components/catalyst/heading';
import { Input } from '@/components/catalyst/input';
import { Select } from '@/components/catalyst/select';
import { Text } from '@/components/catalyst/text';
import AppLayout from '@/layouts/app-layout';

export default function Create() {
    return (
        <>
            <Head title="Invite user" />
            <BackLink href="/users">Users</BackLink>
            <Heading className="mt-4">Invite user</Heading>
            <Text className="mt-2">You'll get a link to send them. It works once, for 7 days.</Text>
            <Form action="/invitations" method="post" className="mt-10 max-w-xl">
                {({ errors, processing }) => (
                    <>
                        <Fieldset>
                            <FieldGroup>
                                <Field>
                                    <Label>Email</Label>
                                    <Input
                                        name="email"
                                        type="email"
                                        autoComplete="off"
                                        autoFocus
                                        required
                                        maxLength={255}
                                        invalid={Boolean(errors.email)}
                                    />
                                    {errors.email && <ErrorMessage>{errors.email}</ErrorMessage>}
                                </Field>
                                <Field>
                                    <Label>Role</Label>
                                    <Description>
                                        Viewers read. Editors change flags. Admins also run environments, keys and
                                        users.
                                    </Description>
                                    <Select name="role" defaultValue="viewer" invalid={Boolean(errors.role)}>
                                        <option value="viewer">Viewer</option>
                                        <option value="editor">Editor</option>
                                        <option value="admin">Admin</option>
                                    </Select>
                                    {errors.role && <ErrorMessage>{errors.role}</ErrorMessage>}
                                </Field>
                            </FieldGroup>
                        </Fieldset>
                        <div className="mt-10 flex justify-end gap-4">
                            <Button plain href="/users">
                                Cancel
                            </Button>
                            <Button type="submit" disabled={processing}>
                                Create link
                            </Button>
                        </div>
                    </>
                )}
            </Form>
        </>
    );
}

Create.layout = AppLayout;
