import { Form } from '@inertiajs/react';
import { useState } from 'react';
import { Button } from '@/components/catalyst/button';
import { Description, ErrorMessage, Field, FieldGroup, Fieldset, Label } from '@/components/catalyst/fieldset';
import { Input } from '@/components/catalyst/input';
import { Select } from '@/components/catalyst/select';
import { Switch, SwitchField } from '@/components/catalyst/switch';
import { Textarea } from '@/components/catalyst/textarea';
import type { Attribute, DataType } from '@/types';

const dataTypes: [DataType, string][] = [
    ['string', 'string'],
    ['number', 'number'],
    ['boolean', 'boolean'],
    ['enum', 'enum, a fixed list of values'],
];

/**
 * The create and edit forms for an attribute. Without `attribute` it creates, and the key and
 * data type are inputs; with one they're fixed. `readOnly` is for viewers: every field disabled,
 * no buttons.
 */
export function AttributeForm({
    attribute,
    action,
    method,
    submitLabel,
    readOnly = false,
}: {
    attribute?: Attribute;
    action: string;
    method: 'post' | 'put';
    submitLabel: string;
    readOnly?: boolean;
}) {
    const [dataType, setDataType] = useState<DataType>(attribute?.data_type ?? 'string');

    return (
        <Form action={action} method={method} className="mt-10 max-w-xl">
            {({ errors, processing }) => (
                <>
                    <Fieldset disabled={readOnly}>
                        <FieldGroup>
                            {attribute ? (
                                <Field disabled>
                                    <Label>Key</Label>
                                    <Description>Fixed when the attribute was declared.</Description>
                                    <Input value={attribute.key} className="font-mono" readOnly />
                                </Field>
                            ) : (
                                <Field>
                                    <Label>Key</Label>
                                    <Description>
                                        Exactly as your apps send it. Dots are fine. It can't change later.
                                    </Description>
                                    <Input
                                        name="key"
                                        className="font-mono"
                                        autoComplete="off"
                                        required
                                        maxLength={64}
                                        placeholder="plan"
                                        invalid={Boolean(errors.key)}
                                    />
                                    {errors.key && <ErrorMessage>{errors.key}</ErrorMessage>}
                                </Field>
                            )}
                            <Field disabled={Boolean(attribute)}>
                                <Label>Data type</Label>
                                <Description>
                                    Decides the operators and values rules offer. It can't change later.
                                </Description>
                                <Select
                                    name={attribute ? undefined : 'data_type'}
                                    value={dataType}
                                    onChange={(event) => setDataType(event.target.value as DataType)}
                                    invalid={Boolean(errors.data_type)}
                                >
                                    {dataTypes.map(([value, words]) => (
                                        <option key={value} value={value}>
                                            {words}
                                        </option>
                                    ))}
                                </Select>
                                {errors.data_type && <ErrorMessage>{errors.data_type}</ErrorMessage>}
                            </Field>
                            {dataType === 'enum' && (
                                <Field>
                                    <Label>Values</Label>
                                    <Description>One per line, in the order rules offer them.</Description>
                                    <Textarea
                                        name="enum_values"
                                        defaultValue={attribute?.enum_values.join('\n')}
                                        rows={5}
                                        className="font-mono"
                                        required
                                        invalid={Boolean(errors.enum_values)}
                                    />
                                    {errors.enum_values && <ErrorMessage>{errors.enum_values}</ErrorMessage>}
                                </Field>
                            )}
                            <Field>
                                <Label>Description</Label>
                                <Description>
                                    Optional. Shown in the list and beside the attribute in forms.
                                </Description>
                                <Textarea
                                    name="description"
                                    defaultValue={attribute?.description ?? ''}
                                    rows={2}
                                    invalid={Boolean(errors.description)}
                                />
                                {errors.description && <ErrorMessage>{errors.description}</ErrorMessage>}
                            </Field>
                            <SwitchField>
                                <Label>Identifier</Label>
                                <Description>
                                    It names a user or account, so it can split rollouts and back ID groups.
                                </Description>
                                <Switch name="identifier" defaultChecked={attribute?.identifier} />
                            </SwitchField>
                        </FieldGroup>
                    </Fieldset>
                    {!readOnly && (
                        <div className="mt-10 flex justify-end gap-4">
                            <Button plain href="/attributes">
                                Cancel
                            </Button>
                            <Button type="submit" disabled={processing}>
                                {submitLabel}
                            </Button>
                        </div>
                    )}
                </>
            )}
        </Form>
    );
}
