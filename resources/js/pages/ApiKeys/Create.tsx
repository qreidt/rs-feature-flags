import { Form, Head } from '@inertiajs/react';
import { BackLink } from '@/components/back-link';
import { Button } from '@/components/catalyst/button';
import { Description, ErrorMessage, Field, FieldGroup, Fieldset, Label } from '@/components/catalyst/fieldset';
import { Heading } from '@/components/catalyst/heading';
import { Input } from '@/components/catalyst/input';
import { Select } from '@/components/catalyst/select';
import { Text } from '@/components/catalyst/text';
import { ProjectSelect } from '@/components/project-select';
import AppLayout from '@/layouts/app-layout';
import type { Environment, Project } from '@/types';

export default function Create({ environments, projects }: { environments: Environment[]; projects: Project[] }) {
    return (
        <>
            <Head title="Create key" />
            <BackLink href="/api-keys">API keys</BackLink>
            <Heading className="mt-4">Create key</Heading>
            <Text className="mt-2">A backend uses it to evaluate flags in one environment.</Text>
            <Form action="/api-keys" method="post" className="mt-10 max-w-xl">
                {({ errors, processing }) => (
                    <>
                        <Fieldset>
                            <FieldGroup>
                                <Field>
                                    <Label>Name</Label>
                                    <Description>
                                        What uses this key, so you know which one to delete later.
                                    </Description>
                                    <Input
                                        name="name"
                                        autoComplete="off"
                                        autoFocus
                                        required
                                        maxLength={100}
                                        invalid={Boolean(errors.name)}
                                    />
                                    {errors.name && <ErrorMessage>{errors.name}</ErrorMessage>}
                                </Field>
                                <Field>
                                    <Label>Environment</Label>
                                    <Description>
                                        Can't change later. To read another environment, create another key.
                                    </Description>
                                    <Select
                                        name="environment_id"
                                        defaultValue=""
                                        required
                                        invalid={Boolean(errors.environment_id)}
                                    >
                                        <option value="" disabled>
                                            Choose an environment
                                        </option>
                                        {environments.map((environment) => (
                                            <option key={environment.id} value={environment.id}>
                                                {environment.key}
                                            </option>
                                        ))}
                                    </Select>
                                    {errors.environment_id && <ErrorMessage>{errors.environment_id}</ErrorMessage>}
                                </Field>
                                <ProjectSelect
                                    projects={projects}
                                    error={errors.project_id}
                                    none="All projects"
                                    hint="Only that project's flags are evaluated. Fixed once created, like the environment."
                                />
                            </FieldGroup>
                        </Fieldset>
                        <div className="mt-10 flex justify-end gap-4">
                            <Button plain href="/api-keys">
                                Cancel
                            </Button>
                            <Button type="submit" disabled={processing}>
                                Create key
                            </Button>
                        </div>
                    </>
                )}
            </Form>
        </>
    );
}

Create.layout = AppLayout;
