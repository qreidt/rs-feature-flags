import { PlusIcon, XMarkIcon } from '@heroicons/react/16/solid';
import { Form } from '@inertiajs/react';
import { useRef, useState } from 'react';
import { Button } from '@/components/catalyst/button';
import { Description, ErrorMessage, Field, FieldGroup, Fieldset, Label, Legend } from '@/components/catalyst/fieldset';
import { Input, InputGroup } from '@/components/catalyst/input';
import { Select } from '@/components/catalyst/select';
import { Switch, SwitchField } from '@/components/catalyst/switch';
import { Code, Text } from '@/components/catalyst/text';
import { Textarea } from '@/components/catalyst/textarea';
import { DefaultValueInput } from '@/components/default-value-input';
import { defaultValueText } from '@/lib/default-value';
import { operatorWords, takesList, valuesFromText, valuesText } from '@/lib/targeting-rules';
import type { Condition, Flag, Operator, TargetingRule } from '@/types';

const MAX_CONDITIONS = 20;

const operators = Object.entries(operatorWords) as [Operator, string][];

/** A condition as the form holds it, with its values as the text the input shows. */
type Row = { key: number; attribute: string; operator: Operator; values: string };

type Errors = Record<string, string>;

function firstError(errors: Errors, path: string): string | undefined {
    return errors[path] ?? Object.entries(errors).find(([key]) => key.startsWith(`${path}.`))?.[1];
}

function ConditionRow({
    row,
    index,
    errors,
    onChange,
    onRemove,
}: {
    row: Row;
    index: number;
    errors: Errors;
    onChange: (row: Row) => void;
    onRemove: () => void;
}) {
    const path = `conditions.${index}`;
    const valuesError = firstError(errors, `${path}.values`);

    const changeOperator = (operator: Operator) =>
        onChange({ ...row, operator, values: valuesText(operator, valuesFromText(row.operator, row.values)) });

    return (
        <div className="rounded-lg border border-zinc-950/10 p-4 dark:border-white/10">
            <div className="flex items-center justify-between gap-4">
                <Text>{index === 0 ? 'If' : 'And'}</Text>
                <Button plain aria-label={`Remove condition ${index + 1}`} onClick={onRemove}>
                    <XMarkIcon />
                </Button>
            </div>
            <div className="mt-2 grid gap-4 sm:grid-cols-3">
                <Field>
                    <Label>Attribute</Label>
                    <Input
                        value={row.attribute}
                        onChange={(event) => onChange({ ...row, attribute: event.target.value })}
                        className="font-mono"
                        autoComplete="off"
                        maxLength={64}
                        placeholder="country"
                        invalid={Boolean(errors[`${path}.attribute`])}
                    />
                    {errors[`${path}.attribute`] && <ErrorMessage>{errors[`${path}.attribute`]}</ErrorMessage>}
                </Field>
                <Field>
                    <Label>Operator</Label>
                    <Select
                        value={row.operator}
                        onChange={(event) => changeOperator(event.target.value as Operator)}
                        invalid={Boolean(errors[`${path}.operator`])}
                    >
                        {operators.map(([operator, words]) => (
                            <option key={operator} value={operator}>
                                {words}
                            </option>
                        ))}
                    </Select>
                    {errors[`${path}.operator`] && <ErrorMessage>{errors[`${path}.operator`]}</ErrorMessage>}
                </Field>
                <Field>
                    <Label>{takesList(row.operator) ? 'Values' : 'Value'}</Label>
                    {takesList(row.operator) && <Description>One per line.</Description>}
                    {takesList(row.operator) ? (
                        <Textarea
                            value={row.values}
                            onChange={(event) => onChange({ ...row, values: event.target.value })}
                            rows={3}
                            className="font-mono"
                            invalid={Boolean(valuesError)}
                        />
                    ) : (
                        <Input
                            value={row.values}
                            onChange={(event) => onChange({ ...row, values: event.target.value })}
                            className="font-mono"
                            autoComplete="off"
                            maxLength={255}
                            invalid={Boolean(valuesError)}
                        />
                    )}
                    {valuesError && <ErrorMessage>{valuesError}</ErrorMessage>}
                </Field>
            </div>
        </div>
    );
}

/** The add and edit forms for a rule. Only the description and the served value are named inputs: the
 * condition rows live in state, and `transform` sends them as a list. */
export function TargetingRuleForm({
    flag,
    action,
    method,
    submitLabel,
    cancelHref,
    rule,
}: {
    flag: Flag;
    action: string;
    method: 'post' | 'put';
    submitLabel: string;
    cancelHref: string;
    rule?: TargetingRule;
}) {
    const lastKey = useRef(0);
    const row = (condition?: Condition): Row => ({
        key: ++lastKey.current,
        attribute: condition?.attribute ?? '',
        operator: condition?.operator ?? 'equals',
        values: condition ? valuesText(condition.operator, condition.values) : '',
    });

    const [rows, setRows] = useState<Row[]>(() =>
        rule ? rule.conditions.map((condition) => row(condition)) : [row()],
    );
    const [rollout, setRollout] = useState(rule?.rollout_percentage != null);

    const conditions = (): Condition[] =>
        rows.map(({ attribute, operator, values }) => ({
            attribute,
            operator,
            values: valuesFromText(operator, values),
        }));

    const replace = (index: number, changed: Row) =>
        setRows((current) => current.map((existing, at) => (at === index ? changed : existing)));
    const remove = (index: number) => setRows((current) => current.filter((_, at) => at !== index));

    return (
        <Form
            action={action}
            method={method}
            transform={(data) => ({ ...data, conditions: conditions() })}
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
                        <div className="mt-6 space-y-4">
                            {rows.length === 0 && <Text>No conditions. This rule matches everyone.</Text>}
                            {rows.map((current, index) => (
                                <ConditionRow
                                    key={current.key}
                                    row={current}
                                    index={index}
                                    errors={errors}
                                    onChange={(changed) => replace(index, changed)}
                                    onRemove={() => remove(index)}
                                />
                            ))}
                        </div>
                        {errors.conditions && <ErrorMessage className="mt-4">{errors.conditions}</ErrorMessage>}
                        <Button
                            outline
                            className="mt-4"
                            disabled={rows.length >= MAX_CONDITIONS}
                            onClick={() => setRows((current) => [...current, row()])}
                        >
                            <PlusIcon />
                            Add condition
                        </Button>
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
                                        {errors.hash_attribute && <ErrorMessage>{errors.hash_attribute}</ErrorMessage>}
                                    </Field>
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
