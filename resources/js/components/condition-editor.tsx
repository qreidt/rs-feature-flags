import { PlusIcon, XMarkIcon } from '@heroicons/react/16/solid';
import { type ReactNode, useRef, useState } from 'react';
import { Button } from '@/components/catalyst/button';
import { Description, ErrorMessage, Field, Label } from '@/components/catalyst/fieldset';
import { Input } from '@/components/catalyst/input';
import { Select } from '@/components/catalyst/select';
import { Text } from '@/components/catalyst/text';
import { Textarea } from '@/components/catalyst/textarea';
import { operatorWords, takesList, valuesFromText, valuesText } from '@/lib/targeting-rules';
import type { Condition, Operator } from '@/types';

const MAX_CONDITIONS = 20;

const operators = Object.entries(operatorWords) as [Operator, string][];

/** A condition as the editor holds it, with its values as the text the input shows. */
type Row = { key: number; attribute: string; operator: Operator; values: string };

type Errors = Record<string, string>;

function firstError(errors: Errors, path: string): string | undefined {
    return errors[path] ?? Object.entries(errors).find(([key]) => key.startsWith(`${path}.`))?.[1];
}

/**
 * The editor's rows, started from `start`, or one blank row without it. The rows live in state
 * rather than named inputs, so a form sends `toConditions()` from its `transform`.
 */
export function useConditionRows(start?: Condition[]) {
    const lastKey = useRef(0);
    const row = (condition?: Condition): Row => ({
        key: ++lastKey.current,
        attribute: condition?.attribute ?? '',
        operator: condition?.operator ?? 'equals',
        values: condition ? valuesText(condition.operator, condition.values) : '',
    });

    const [rows, setRows] = useState<Row[]>(() => (start ? start.map((condition) => row(condition)) : [row()]));

    return {
        rows,
        add: () => setRows((current) => [...current, row()]),
        change: (index: number, changed: Row) =>
            setRows((current) => current.map((existing, at) => (at === index ? changed : existing))),
        remove: (index: number) => setRows((current) => current.filter((_, at) => at !== index)),
        toConditions: (): Condition[] =>
            rows.map(({ attribute, operator, values }) => ({
                attribute,
                operator,
                values: valuesFromText(operator, values),
            })),
    };
}

export type ConditionRows = ReturnType<typeof useConditionRows>;

function ConditionRow({
    row,
    index,
    errors,
    readOnly,
    onChange,
    onRemove,
}: {
    row: Row;
    index: number;
    errors: Errors;
    readOnly: boolean;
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
                {!readOnly && (
                    <Button plain aria-label={`Remove condition ${index + 1}`} onClick={onRemove}>
                        <XMarkIcon />
                    </Button>
                )}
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

/**
 * The condition rows with Add condition, for the rule form and the condition group form. `readOnly`
 * drops the buttons; a disabled `Fieldset` around it disables the inputs.
 */
export function ConditionEditor({
    rows,
    errors,
    empty,
    readOnly = false,
}: {
    rows: ConditionRows;
    errors: Errors;
    empty: ReactNode;
    readOnly?: boolean;
}) {
    return (
        <>
            <div className="mt-6 space-y-4">
                {rows.rows.length === 0 && <Text>{empty}</Text>}
                {rows.rows.map((current, index) => (
                    <ConditionRow
                        key={current.key}
                        row={current}
                        index={index}
                        errors={errors}
                        readOnly={readOnly}
                        onChange={(changed) => rows.change(index, changed)}
                        onRemove={() => rows.remove(index)}
                    />
                ))}
            </div>
            {/* Not an ErrorMessage: that needs a Field around it, and this error belongs to the whole list. */}
            {errors.conditions && (
                <p role="alert" className="mt-4 text-base/6 text-red-600 sm:text-sm/6 dark:text-red-500">
                    {errors.conditions}
                </p>
            )}
            {!readOnly && (
                <Button outline className="mt-4" disabled={rows.rows.length >= MAX_CONDITIONS} onClick={rows.add}>
                    <PlusIcon />
                    Add condition
                </Button>
            )}
        </>
    );
}
