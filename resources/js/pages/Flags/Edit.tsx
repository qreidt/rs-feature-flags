import { Form, Head } from '@inertiajs/react';
import { Button } from '@/components/catalyst/button';
import { Description, ErrorMessage, Field, FieldGroup, Fieldset, Label } from '@/components/catalyst/fieldset';
import { Heading } from '@/components/catalyst/heading';
import { Input } from '@/components/catalyst/input';
import { Text } from '@/components/catalyst/text';
import { Textarea } from '@/components/catalyst/textarea';
import { ProjectSelect } from '@/components/project-select';
import AppLayout from '@/layouts/app-layout';
import { crumbs, flagCrumb } from '@/lib/crumbs';
import type { Flag, Project } from '@/types';

type EditProps = {
    flag: Flag;
    projects: Project[];
};

export default function Edit({ flag, projects }: EditProps) {
    const href = `/flags/${flag.key}`;

    return (
        <>
            <Head title={`Edit ${flag.key}`} />
            <Heading>Edit flag</Heading>
            <Text className="mt-2 max-w-xl">The description and project save at once, without a draft.</Text>
            <Form action={href} method="put" className="mt-10 max-w-xl">
                {({ errors, processing }) => (
                    <>
                        <Fieldset>
                            <FieldGroup>
                                <Field disabled>
                                    <Label>Key</Label>
                                    <Description>Fixed when the flag was created.</Description>
                                    <Input value={flag.key} className="font-mono" readOnly />
                                </Field>
                                <Field disabled>
                                    <Label>Type</Label>
                                    <Description>Fixed when the flag was created.</Description>
                                    <Input value={flag.value_type} readOnly />
                                </Field>
                                <Field>
                                    <Label>Description</Label>
                                    <Textarea
                                        name="description"
                                        defaultValue={flag.description ?? ''}
                                        rows={3}
                                        invalid={Boolean(errors.description)}
                                    />
                                    {errors.description && <ErrorMessage>{errors.description}</ErrorMessage>}
                                </Field>
                                <ProjectSelect projects={projects} start={flag.project_id} error={errors.project_id} />
                            </FieldGroup>
                        </Fieldset>
                        <div className="mt-10 flex justify-end gap-4">
                            <Button plain href={href}>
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

Edit.layout = ({ flag }: EditProps) => [AppLayout, crumbs(flagCrumb(flag), { name: 'Edit' })];
