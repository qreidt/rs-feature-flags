import { Form, router } from '@inertiajs/react';
import { useRef, useState } from 'react';
import { Button } from '@/components/catalyst/button';
import { DialogActions, DialogBody } from '@/components/catalyst/dialog';
import { Description, ErrorMessage, Field, FieldGroup, Fieldset, Label, Legend } from '@/components/catalyst/fieldset';
import { Input } from '@/components/catalyst/input';
import { Switch, SwitchField } from '@/components/catalyst/switch';
import { Code, Text } from '@/components/catalyst/text';
import { ConditionEditor, useConditionRows } from '@/components/condition-editor';
import { DefaultValueInput } from '@/components/default-value-input';
import { IdentifierField } from '@/components/identifier-field';
import { PercentageField } from '@/components/percentage-input';
import { defaultValueText } from '@/lib/default-value';
import type { Attribute, Flag, GroupSummary, TargetingRule } from '@/types';

/** What a rollout starts at when it's switched on: few enough users to watch before widening it. */
const FIRST_PERCENTAGE = 10;

/** It's only in the draft, so it asks nothing: discarding the draft brings the rule back. */
function DeleteRule({ url, onDeleted }: { url: string; onDeleted: () => void }) {
    const [deleting, setDeleting] = useState(false);

    const destroy = () =>
        router.delete(url, {
            preserveScroll: true,
            onStart: () => setDeleting(true),
            onFinish: () => setDeleting(false),
            onSuccess: onDeleted,
        });

    return (
        <Button outline className="sm:mr-auto" disabled={deleting} onClick={destroy}>
            Delete rule
        </Button>
    );
}

/** The body and footer of the rule dialog. Only some fields are named inputs: the condition rows live in
 * state, and `transform` sends them as a list. */
export function TargetingRuleForm({
    flag,
    rulesUrl,
    groups,
    attributes,
    rule,
    onClose,
}: {
    flag: Flag;
    /** The rules of its environment, such as `/flags/checkout/environments/production/rules`. */
    rulesUrl: string;
    groups: GroupSummary[];
    attributes: Attribute[];
    rule?: TargetingRule;
    onClose: () => void;
}) {
    const conditionRows = useConditionRows(rule?.conditions);
    const [rollout, setRollout] = useState(rule?.rollout_percentage != null);
    const url = rule ? `${rulesUrl}/${rule.id}` : rulesUrl;
    const fields = useRef<HTMLDivElement>(null);

    // The save button is below the fields, so an error can be out of sight. Waits for the errors to render.
    const showFirstError = () =>
        setTimeout(() => {
            const first = fields.current?.querySelector<HTMLElement>('[aria-invalid="true"], [role="alert"]');
            first?.focus({ preventScroll: true });
            first?.scrollIntoView({ block: 'center' });
        });

    return (
        <Form
            action={url}
            method={rule ? 'put' : 'post'}
            options={{ preserveScroll: true, preserveState: true }}
            transform={(data) => ({ ...data, conditions: conditionRows.toConditions() })}
            onSuccess={onClose}
            onError={showFirstError}
        >
            {({ errors, processing }) => (
                <>
                    <DialogBody>
                        <div ref={fields} className="space-y-10">
                            <Field>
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
                            <Fieldset>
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
                            <DefaultValueInput
                                type={flag.value_type}
                                start={rule ? defaultValueText(flag.value_type, rule.value) : undefined}
                                error={errors.value}
                                name="value"
                                label="Serve"
                                when="when every condition matches"
                            />
                            {/* Off, the two inputs aren't rendered, so the rule saves no percentage and goes back to `id`. */}
                            <FieldGroup>
                                <SwitchField>
                                    <Label>Roll out to a percentage of users</Label>
                                    <Description>
                                        Of the users who match, only this share gets the value. The rest move on to the
                                        next rule.
                                    </Description>
                                    <Switch checked={rollout} onChange={setRollout} />
                                </SwitchField>
                                {rollout && (
                                    <>
                                        <PercentageField
                                            start={rule?.rollout_percentage ?? FIRST_PERCENTAGE}
                                            error={errors.rollout_percentage}
                                        />
                                        {attributes.length > 0 ? (
                                            <IdentifierField
                                                name="hash_attribute"
                                                label="Bucket users by"
                                                description="Users with the same value always get the same result. Only identifier attributes can split users."
                                                attributes={attributes}
                                                start={
                                                    rule?.rollout_percentage != null ? rule.hash_attribute : undefined
                                                }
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
                        </div>
                    </DialogBody>
                    <DialogActions>
                        {rule && <DeleteRule url={url} onDeleted={onClose} />}
                        <Button plain onClick={onClose}>
                            Cancel
                        </Button>
                        <Button type="submit" disabled={processing}>
                            Save to draft
                        </Button>
                    </DialogActions>
                </>
            )}
        </Form>
    );
}
