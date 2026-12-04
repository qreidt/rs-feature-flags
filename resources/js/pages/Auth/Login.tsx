import { Form, Head } from '@inertiajs/react';
import { Button } from '@/components/catalyst/button';
import { Checkbox, CheckboxField } from '@/components/catalyst/checkbox';
import { ErrorMessage, Field, Label } from '@/components/catalyst/fieldset';
import { Heading } from '@/components/catalyst/heading';
import { Input } from '@/components/catalyst/input';
import AuthLayout from '@/layouts/auth-layout';

export default function Login() {
    return (
        <>
            <Head title="Sign in" />
            <Form
                action="/login"
                method="post"
                resetOnError={['password']}
                className="grid w-full max-w-sm grid-cols-1 gap-8"
            >
                {({ errors, processing }) => (
                    <>
                        <Heading>Sign in to your account</Heading>
                        <Field>
                            <Label>Email</Label>
                            <Input
                                type="email"
                                name="email"
                                autoComplete="username"
                                autoFocus
                                required
                                invalid={Boolean(errors.email)}
                            />
                            {errors.email && <ErrorMessage>{errors.email}</ErrorMessage>}
                        </Field>
                        <Field>
                            <Label>Password</Label>
                            <Input
                                type="password"
                                name="password"
                                autoComplete="current-password"
                                required
                                invalid={Boolean(errors.password)}
                            />
                            {errors.password && <ErrorMessage>{errors.password}</ErrorMessage>}
                        </Field>
                        <CheckboxField>
                            <Checkbox name="remember" />
                            <Label>Remember me</Label>
                        </CheckboxField>
                        <Button type="submit" className="w-full" disabled={processing}>
                            Sign in
                        </Button>
                    </>
                )}
            </Form>
        </>
    );
}

Login.layout = AuthLayout;
