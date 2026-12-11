import { Form } from '@inertiajs/react';
import { useState } from 'react';
import { Button } from '@/components/catalyst/button';
import { Description, ErrorMessage, Field, FieldGroup, Fieldset, Label, Legend } from '@/components/catalyst/fieldset';
import { Input, InputGroup } from '@/components/catalyst/input';
import { Switch, SwitchField } from '@/components/catalyst/switch';
import { Code, Text } from '@/components/catalyst/text';
import { ConditionEditor, useConditionRows } from '@/components/condition-editor';
import { DefaultValueInput } from '@/components/default-value-input';
import { IdentifierField } from '@/components/identifier-field';
import { defaultValueText } from '@/lib/default-value';
import type { Attribute, Flag, GroupSummary, TargetingRule } from '@/types';

/** The add and edit forms for a rule. Only the description and the served value are named inputs: the
 * condition rows live in state, and `transform` sends them as a list. */
export function TargetingRuleForm({
    flag,
    action,
    method,
    submitLabel,
    cancelHref,
    groups,
    attributes,
    rule,
}: {
    flag: Flag;
    action: string;
    method: 'post' | 'put';
    submitLabel: string;
    cancelHref: string;
    groups: GroupSummary[];
    /** The schema. With some, attributes and the hash attribute are picked from it. */
    attributes: Attribute[];
    rule?: TargetingRule;
}) {
    const conditionRows = useConditionRows(rule?.conditions);
    const [rollout, setRollout] = useState(rule?.rollout_percentage != null);

    return (
        <Form
            action={action}
            method={method}
            transform={(data) => ({ ...data, conditions: conditionRows.toConditions() })}
            className="mt-10 max-w-3xl"
        >
            {({ errors, processing }) => (
                <>
                    <Fieldset>
                        <FieldGroup>
                            <Field className="max-w-xl">
                                <Label>Description</Label>
                                <Description>Optional. A note for admins, such as "Brazilian pro users".</Description>
                                <Input
                                    name="description"
                                    defaultValue={rule?.description ?? ''}
                                    maxLength={255}
                                    invalid={Boolean(errors.description)}
                                />
                                {errors.description && <ErrorMessage>{errors.description}</ErrorMessage>}
                            </Field>
                        </FieldGroup>
                    </Fieldset>
                    <Fieldset className="mt-10">
                        <Legend>Conditions</Legend>
                        <Text>Every condition must match for the rule to serve its value.</Text>
                        <ConditionEditor
                            rows={conditionRows}
                            errors={errors}
                            groups={groups}
                            attributes={attributes}
                            empty="No conditions. This rule matches everyone."
                        />
                    </Fieldset>
                    {/* Off, the two inputs aren't rendered, so the rule saves no percentage and goes back to `id`. */}
                    <Fieldset className="mt-10 max-w-xl">
                        <FieldGroup>
                            <SwitchField>
                                <Label>Roll out to a percentage of users</Label>
                                <Description>
                                    Of the users who match, only this share gets the value. The rest move on to the next
                                    rule.
                                </Description>
                                <Switch checked={rollout} onChange={setRollout} />
                            </SwitchField>
                            {rollout && (
                                <>
                                    <Field>
                                        <Label>Percentage</Label>
                                        {/* Narrows the input but not its error, which `Field` spaces as a control. */}
                                        <div data-slot="control" className="max-w-40">
                                            <InputGroup>
                                                <Input
                                                    name="rollout_percentage"
                                                    defaultValue={rule?.rollout_percentage ?? ''}
                                                    inputMode="numeric"
                                                    autoComplete="off"
                                                    required
                                                    invalid={Boolean(errors.rollout_percentage)}
                                                />
                                                <span data-slot="icon" className="text-center text-base/5 sm:text-sm/4">
                                                    %
                                                </span>
                                            </InputGroup>
                                        </div>
                                        {errors.rollout_percentage && (
                                            <ErrorMessage>{errors.rollout_percentage}</ErrorMessage>
                                        )}
                                    </Field>
                                    {attributes.length > 0 ? (
                                        <IdentifierField
                                            name="hash_attribute"
                                            label="Bucket users by"
                                            description="Users with the same value always get the same result. Only identifier attributes can split users."
                                            attributes={attributes}
                                            start={rule?.rollout_percentage != null ? rule.hash_attribute : undefined}
                                            error={errors.hash_attribute}
                                        />
                                    ) : (
                                        <Field>
                                            <Label>Bucket users by</Label>
                                            <Description>
                                                Users with the same value always get the same result. Use{' '}
                                                <Code>account_id</Code> to keep accounts together.
                                            </Description>
                                            <Input
                                                name="hash_attribute"
                                                defaultValue={rule?.hash_attribute ?? 'id'}
                                                className="font-mono"
                                                autoComplete="off"
                                                maxLength={64}
                                                required
                                                invalid={Boolean(errors.hash_attribute)}
                                            />
                                            {errors.hash_attribute && (
                                                <ErrorMessage>{errors.hash_attribute}</ErrorMessage>
                                            )}
                                        </Field>
                                    )}
                                </>
                            )}
                        </FieldGroup>
                    </Fieldset>
                    <Fieldset className="mt-10 max-w-xl">
                        <FieldGroup>
                            <DefaultValueInput
                                key={flag.value_type}
                                type={flag.value_type}
                                start={rule ? defaultValueText(flag.value_type, rule.value) : undefined}
                                error={errors.value}
                                name="value"
                                label="Serve"
                                when="when every condition matches"
                            />
                        </FieldGroup>
                    </Fieldset>
                    <div className="mt-10 flex max-w-xl justify-end gap-4">
                        <Button plain href={cancelHref}>
                            Cancel
                        </Button>
                        <Button type="submit" disabled={processing}>
                            {submitLabel}
                        </Button>
                    </div>
                </>
            )}
        </Form>
    );
}
