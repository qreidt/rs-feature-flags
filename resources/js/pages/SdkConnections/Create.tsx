import { Form, Head } from '@inertiajs/react';
import { BackLink } from '@/components/back-link';
import { Button } from '@/components/catalyst/button';
import { Description, ErrorMessage, Field, FieldGroup, Fieldset, Label } from '@/components/catalyst/fieldset';
import { Heading } from '@/components/catalyst/heading';
import { Input } from '@/components/catalyst/input';
import { Select } from '@/components/catalyst/select';
import { ProjectSelect } from '@/components/project-select';
import AppLayout from '@/layouts/app-layout';
import type { Environment, Project } from '@/types';

export default function Create({ environments, projects }: { environments: Environment[]; projects: Project[] }) {
    return (
        <>
            <Head title="Create connection" />
            <BackLink href="/sdk-connections">SDK connections</BackLink>
            <Heading className="mt-4">Create connection</Heading>
            <Form action="/sdk-connections" method="post" className="mt-10 max-w-xl">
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
                                        autoComplete="off"
                                        autoFocus
                                        required
                                        maxLength={64}
                                        invalid={Boolean(errors.name)}
                                    />
                                    {errors.name && <ErrorMessage>{errors.name}</ErrorMessage>}
                                </Field>
                                <Field>
                                    <Label>Environment</Label>
                                    <Description>
                                        Can't change later. To point an app at another environment, create a new
                                        connection.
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
                                    hint="Only that project's flags reach the app. Fixed once created, like the environment."
                                />
                            </FieldGroup>
                        </Fieldset>
                        <div className="mt-10 flex justify-end gap-4">
                            <Button plain href="/sdk-connections">
                                Cancel
                            </Button>
                            <Button type="submit" disabled={processing}>
                                Create connection
                            </Button>
                        </div>
                    </>
                )}
            </Form>
        </>
    );
}

Create.layout = AppLayout;
