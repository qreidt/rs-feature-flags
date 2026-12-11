import { Form, Head } from '@inertiajs/react';
import { BackLink } from '@/components/back-link';
import { Button } from '@/components/catalyst/button';
import { Description, ErrorMessage, Field, FieldGroup, Fieldset, Label } from '@/components/catalyst/fieldset';
import { Heading } from '@/components/catalyst/heading';
import { Input } from '@/components/catalyst/input';
import { Text } from '@/components/catalyst/text';
import { Textarea } from '@/components/catalyst/textarea';
import { DefaultValueInput } from '@/components/default-value-input';
import { ProjectSelect } from '@/components/project-select';
import AppLayout from '@/layouts/app-layout';
import { defaultValueText } from '@/lib/default-value';
import type { Flag, Project } from '@/types';

type EditProps = {
    flag: Flag;
    /** The draft's default value when a draft is open, otherwise the live one. */
    default_value: unknown;
    projects: Project[];
};

export default function Edit({ flag, default_value, projects }: EditProps) {
    const href = `/flags/${flag.key}`;

    return (
        <>
            <Head title={`Edit ${flag.key}`} />
            <BackLink href={href}>{flag.key}</BackLink>
            <Heading className="mt-4">Edit flag</Heading>
            <Text className="mt-2 max-w-xl">
                The description and project save at once. A new default value goes to the flag's draft, and apps keep
                the live one until the draft is published.
            </Text>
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
                                <DefaultValueInput
                                    type={flag.value_type}
                                    start={defaultValueText(flag.value_type, default_value)}
                                    error={errors.default_value}
                                />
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

Edit.layout = AppLayout;
