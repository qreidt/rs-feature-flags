import { Form, Head, usePage } from '@inertiajs/react';
import { Button } from '@/components/catalyst/button';
import { ErrorMessage, Field, Label } from '@/components/catalyst/fieldset';
import { Heading } from '@/components/catalyst/heading';
import { Input } from '@/components/catalyst/input';
import { Text } from '@/components/catalyst/text';
import AuthLayout from '@/layouts/auth-layout';
import type { Role } from '@/types';

const invitedAs: Record<Role, string> = {
    viewer: 'a viewer',
    editor: 'an editor',
    admin: 'an admin',
};

export default function Accept({ email, role }: { email: string; role: Role }) {
    // The link's own URL, so no prop has to repeat its token.
    const { url } = usePage();

    return (
        <>
            <Head title="Create your account" />
            <Form
                action={url}
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="grid w-full max-w-sm grid-cols-1 gap-8"
            >
                {({ errors, processing }) => (
                    <>
                        <div>
                            <Heading>Create your account</Heading>
                            <Text className="mt-2">You were invited as {invitedAs[role]}.</Text>
                        </div>
                        <Field>
                            <Label>Email</Label>
                            <Input type="email" value={email} readOnly autoComplete="username" />
                        </Field>
                        <Field>
                            <Label>Name</Label>
                            <Input
                                name="name"
                                autoComplete="name"
                                autoFocus
                                required
                                invalid={Boolean(errors.name)}
                            />
                            {errors.name && <ErrorMessage>{errors.name}</ErrorMessage>}
                        </Field>
                        <Field>
                            <Label>Password</Label>
                            <Input
                                type="password"
                                name="password"
                                autoComplete="new-password"
                                required
                                invalid={Boolean(errors.password)}
                            />
                            {errors.password && <ErrorMessage>{errors.password}</ErrorMessage>}
                        </Field>
                        <Field>
                            <Label>Confirm password</Label>
                            <Input type="password" name="password_confirmation" autoComplete="new-password" required />
                        </Field>
                        <Button type="submit" className="w-full" disabled={processing}>
                            Create account
                        </Button>
                    </>
                )}
            </Form>
        </>
    );
}

Accept.layout = AuthLayout;
