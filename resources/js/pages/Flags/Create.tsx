import { Form, Head } from '@inertiajs/react';
import { useState } from 'react';
import { BackLink } from '@/components/back-link';
import { Button } from '@/components/catalyst/button';
import { Description, ErrorMessage, Field, FieldGroup, Fieldset, Label } from '@/components/catalyst/fieldset';
import { Heading } from '@/components/catalyst/heading';
import { Input } from '@/components/catalyst/input';
import { Select } from '@/components/catalyst/select';
import { Textarea } from '@/components/catalyst/textarea';
import { DefaultValueInput } from '@/components/default-value-input';
import { ProjectSelect } from '@/components/project-select';
import AppLayout from '@/layouts/app-layout';
import type { Project, ValueType } from '@/types';

const types: { value: ValueType; label: string }[] = [
    { value: 'boolean', label: 'Boolean' },
    { value: 'string', label: 'String' },
    { value: 'number', label: 'Number' },
    { value: 'json', label: 'JSON' },
];

export default function Create({ projects }: { projects: Project[] }) {
    const [valueType, setValueType] = useState<ValueType>('boolean');

    return (
        <>
            <Head title="Create flag" />
            <BackLink href="/flags">Flags</BackLink>
            <Heading className="mt-4">Create flag</Heading>
            <Form action="/flags" method="post" className="mt-10 max-w-xl">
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
                                    <Label>Type</Label>
                                    <Description>It can't change later.</Description>
                                    <Select
                                        name="value_type"
                                        value={valueType}
                                        onChange={(event) => setValueType(event.target.value as ValueType)}
                                        invalid={Boolean(errors.value_type)}
                                    >
                                        {types.map((type) => (
                                            <option key={type.value} value={type.value}>
                                                {type.label}
                                            </option>
                                        ))}
                                    </Select>
                                    {errors.value_type && <ErrorMessage>{errors.value_type}</ErrorMessage>}
                                </Field>
                                <Field>
                                    <Label>Description</Label>
                                    <Textarea name="description" rows={3} invalid={Boolean(errors.description)} />
                                    {errors.description && <ErrorMessage>{errors.description}</ErrorMessage>}
                                </Field>
                                <ProjectSelect projects={projects} error={errors.project_id} />
                                <DefaultValueInput key={valueType} type={valueType} error={errors.default_value} />
                            </FieldGroup>
                        </Fieldset>
                        <div className="mt-10 flex justify-end gap-4">
                            <Button plain href="/flags">
                                Cancel
                            </Button>
                            <Button type="submit" disabled={processing}>
                                Create flag
                            </Button>
                        </div>
                    </>
                )}
            </Form>
        </>
    );
}

Create.layout = AppLayout;
