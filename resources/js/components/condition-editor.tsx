import { PlusIcon, XMarkIcon } from '@heroicons/react/16/solid';
import { type ReactNode, useRef, useState } from 'react';
import { Button } from '@/components/catalyst/button';
import { Checkbox, CheckboxField, CheckboxGroup } from '@/components/catalyst/checkbox';
import { Description, ErrorMessage, Field, Label } from '@/components/catalyst/fieldset';
import { Input } from '@/components/catalyst/input';
import { Select } from '@/components/catalyst/select';
import { Text, TextLink } from '@/components/catalyst/text';
import { Textarea } from '@/components/catalyst/textarea';
import { operatorsFor } from '@/lib/attribute-operators';
import { groupSize } from '@/lib/saved-groups';
import {
    groupKindOf,
    operatorWords,
    readsAttribute,
    takesList,
    valuesFromText,
    valuesText,
} from '@/lib/targeting-rules';
import type { Attribute, Condition, GroupKind, GroupSummary, Operator } from '@/types';

const MAX_CONDITIONS = 20;

const allOperators = Object.keys(operatorWords) as Operator[];
const conditionGroupOperators: Operator[] = ['matches_group', 'not_matches_group'];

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
        // A row keeps a hidden attribute, in case its operator changes back, but doesn't send it.
        toConditions: (): Condition[] =>
            rows.map(({ attribute, operator, values }) => ({
                attribute: readsAttribute(operator) ? attribute : '',
                operator,
                values: valuesFromText(operator, values),
            })),
    };
}

export type ConditionRows = ReturnType<typeof useConditionRows>;

/**
 * The operator select's two lists. A declared attribute offers its own operators, and any other
 * name every operator, as without a schema. The row's own operator stays listed even when it
 * doesn't fit, so an existing rule reads as saved and the server names the problem.
 */
function operatorChoices(declared: Attribute | undefined, withGroups: boolean, current: Operator) {
    const offered = declared ? operatorsFor(declared) : allOperators;
    const values = offered.filter((operator) => groupKindOf(operator) === null);
    const groups = withGroups
        ? [...offered.filter((operator) => groupKindOf(operator) === 'ids'), ...conditionGroupOperators]
        : [];

    if (!values.includes(current) && !groups.includes(current)) {
        (groupKindOf(current) ? groups : values).push(current);
    }

    return { values, groups };
}

/** Whether a declared attribute takes `operator`. The condition group pair reads none, so any does. */
function fits(attribute: Attribute, operator: Operator): boolean {
    return operatorsFor(attribute).includes(operator) || groupKindOf(operator) === 'conditions';
}

/** A select of fixed choices, starting at "Choose a value". A saved value that isn't a choice stays as one more. */
function ChoiceSelect({
    value,
    choices,
    invalid,
    onChange,
}: {
    value: string;
    choices: string[];
    invalid: boolean;
    onChange: (value: string) => void;
}) {
    const stray = value !== '' && !choices.includes(value);

    return (
        <Select
            value={value}
            onChange={(event) => onChange(event.target.value)}
            className="font-mono"
            invalid={invalid}
        >
            <option value="" disabled>
                Choose a value
            </option>
            {choices.map((choice) => (
                <option key={choice} value={choice}>
                    {choice}
                </option>
            ))}
            {stray && <option value={value}>{value} · not a value</option>}
        </Select>
    );
}

/** A checkbox per enum value, for `in` and `not_in`. Saved values outside the list stay, so they can be unticked. */
function EnumChoices({
    attribute,
    row,
    error,
    onChange,
}: {
    attribute: Attribute;
    row: Row;
    error?: string;
    onChange: (row: Row) => void;
}) {
    const picked = valuesFromText(row.operator, row.values);
    const choices = [...attribute.enum_values, ...picked.filter((value) => !attribute.enum_values.includes(value))];

    const toggle = (value: string, on: boolean) =>
        onChange({
            ...row,
            values: choices.filter((choice) => (choice === value ? on : picked.includes(choice))).join('\n'),
        });

    return (
        <fieldset>
            <legend className="text-base/6 font-medium text-zinc-950 sm:text-sm/6 dark:text-white">Values</legend>
            <CheckboxGroup className="mt-3">
                {choices.map((choice) => (
                    <CheckboxField key={choice}>
                        <Checkbox checked={picked.includes(choice)} onChange={(on) => toggle(choice, on)} />
                        <Label className="font-mono">
                            {choice}
                            {!attribute.enum_values.includes(choice) && ' · not a value'}
                        </Label>
                    </CheckboxField>
                ))}
            </CheckboxGroup>
            {error && (
                <p role="alert" className="mt-3 text-base/6 text-red-600 sm:text-sm/6 dark:text-red-500">
                    {error}
                </p>
            )}
        </fieldset>
    );
}

/** The value input for a condition's operator, typed by a declared attribute. */
function ValueField({
    row,
    declared,
    error,
    onChange,
}: {
    row: Row;
    declared?: Attribute;
    error?: string;
    onChange: (row: Row) => void;
}) {
    const list = takesList(row.operator);
    const setValues = (values: string) => onChange({ ...row, values });

    if (declared?.data_type === 'enum' && list) {
        return <EnumChoices attribute={declared} row={row} error={error} onChange={onChange} />;
    }

    const choices =
        declared?.data_type === 'boolean'
            ? ['true', 'false']
            : declared?.data_type === 'enum'
              ? declared.enum_values
              : null;

    return (
        <Field>
            <Label>{list ? 'Values' : 'Value'}</Label>
            {list && <Description>One per line.</Description>}
            {choices ? (
                <ChoiceSelect value={row.values} choices={choices} invalid={Boolean(error)} onChange={setValues} />
            ) : list ? (
                <Textarea
                    value={row.values}
                    onChange={(event) => setValues(event.target.value)}
                    rows={3}
                    className="font-mono"
                    invalid={Boolean(error)}
                />
            ) : (
                <Input
                    value={row.values}
                    onChange={(event) => setValues(event.target.value)}
                    className="font-mono"
                    autoComplete="off"
                    maxLength={255}
                    inputMode={declared?.data_type === 'number' ? 'decimal' : undefined}
                    invalid={Boolean(error)}
                />
            )}
            {error && <ErrorMessage>{error}</ErrorMessage>}
        </Field>
    );
}

/** The attribute select: the schema's attributes with their types, and a saved name outside it as one more. */
function AttributeSelect({
    row,
    attributes,
    declared,
    error,
    onChange,
}: {
    row: Row;
    attributes: Attribute[];
    declared?: Attribute;
    error?: string;
    onChange: (key: string) => void;
}) {
    const stray = row.attribute !== '' && !declared;

    return (
        <Field>
            <Label>Attribute</Label>
            <Select value={row.attribute} onChange={(event) => onChange(event.target.value)} invalid={Boolean(error)}>
                <option value="" disabled>
                    Choose an attribute
                </option>
                {attributes.map((attribute) => (
                    <option key={attribute.key} value={attribute.key}>
                        {attribute.key} · {attribute.data_type}
                    </option>
                ))}
                {stray && <option value={row.attribute}>{row.attribute} · not in the schema</option>}
            </Select>
            {declared?.description && <Description>{declared.description}</Description>}
            {error && <ErrorMessage>{error}</ErrorMessage>}
        </Field>
    );
}

/** A select of the groups of one kind. Picking an ID group takes its attribute, which stays editable. */
function GroupField({
    row,
    kind,
    groups,
    error,
    onChange,
}: {
    row: Row;
    kind: GroupKind;
    groups: GroupSummary[];
    error?: string;
    onChange: (row: Row) => void;
}) {
    const choices = groups.filter((group) => group.kind === kind);

    const pick = (key: string) => {
        const group = choices.find((choice) => choice.key === key);
        const attribute = kind === 'ids' && group ? group.attribute : row.attribute;

        onChange({ ...row, attribute, values: key });
    };

    return (
        <Field className={readsAttribute(row.operator) ? undefined : 'sm:col-span-2'}>
            <Label>Group</Label>
            <Select value={row.values} onChange={(event) => pick(event.target.value)} invalid={Boolean(error)}>
                <option value="" disabled>
                    Choose a group
                </option>
                {choices.map((group) => (
                    <option key={group.key} value={group.key}>
                        {group.name} ({groupSize(group)})
                    </option>
                ))}
            </Select>
            {choices.length === 0 && (
                <Description>
                    No {kind === 'ids' ? 'ID' : 'condition'} groups yet. Add one under{' '}
                    <TextLink href="/saved-groups">Saved groups</TextLink>.
                </Description>
            )}
            {error && <ErrorMessage>{error}</ErrorMessage>}
        </Field>
    );
}

function ConditionRow({
    row,
    index,
    errors,
    groups,
    attributes,
    readOnly,
    onChange,
    onRemove,
}: {
    row: Row;
    index: number;
    errors: Errors;
    groups?: GroupSummary[];
    attributes: Attribute[];
    readOnly: boolean;
    onChange: (row: Row) => void;
    onRemove: () => void;
}) {
    const path = `conditions.${index}`;
    const valuesError = firstError(errors, `${path}.values`);
    const kind = groupKindOf(row.operator);
    const declared = attributes.find((attribute) => attribute.key === row.attribute);
    const choices = operatorChoices(declared, Boolean(groups), row.operator);

    // The operator stays if the new attribute allows it, else `equals`, which every type allows. Values
    // carry over only where they still read the same: a group's key, or between two strings or two numbers.
    const changeAttribute = (key: string) => {
        const next = attributes.find((attribute) => attribute.key === key);
        const operator = !next || fits(next, row.operator) ? row.operator : 'equals';
        const sameType =
            declared?.data_type === next?.data_type && (next?.data_type === 'string' || next?.data_type === 'number');
        const keepsValues = operator === row.operator && (kind !== null || sameType);

        onChange({ ...row, attribute: key, operator, values: keepsValues ? row.values : '' });
    };

    // A value only carries over to an operator that takes the same kind, so a country never lands
    // in a group select.
    const changeOperator = (operator: Operator) =>
        onChange({
            ...row,
            operator,
            values:
                groupKindOf(operator) === kind ? valuesText(operator, valuesFromText(row.operator, row.values)) : '',
        });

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
                {readsAttribute(row.operator) && attributes.length > 0 && (
                    <AttributeSelect
                        row={row}
                        attributes={attributes}
                        declared={declared}
                        error={errors[`${path}.attribute`]}
                        onChange={changeAttribute}
                    />
                )}
                {readsAttribute(row.operator) && attributes.length === 0 && (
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
                )}
                <Field>
                    <Label>Operator</Label>
                    <Select
                        value={row.operator}
                        onChange={(event) => changeOperator(event.target.value as Operator)}
                        invalid={Boolean(errors[`${path}.operator`])}
                    >
                        {choices.values.map((operator) => (
                            <option key={operator} value={operator}>
                                {operatorWords[operator]}
                            </option>
                        ))}
                        {choices.groups.length > 0 && (
                            <optgroup label="Saved groups">
                                {choices.groups.map((operator) => (
                                    <option key={operator} value={operator}>
                                        {operatorWords[operator]}
                                    </option>
                                ))}
                            </optgroup>
                        )}
                    </Select>
                    {errors[`${path}.operator`] && <ErrorMessage>{errors[`${path}.operator`]}</ErrorMessage>}
                </Field>
                {kind ? (
                    <GroupField row={row} kind={kind} groups={groups ?? []} error={valuesError} onChange={onChange} />
                ) : (
                    <ValueField row={row} declared={declared} error={valuesError} onChange={onChange} />
                )}
            </div>
        </div>
    );
}

/**
 * The condition rows with Add condition, for the rule form and the condition group form. `groups`
 * offers the group operators, which a group's own conditions can't use. `attributes` is the schema:
 * with some, each row picks a declared attribute and gets the operators and value field its type
 * allows; with none, the attribute is free text. `readOnly` drops the buttons; a disabled
 * `Fieldset` around it disables the inputs.
 */
export function ConditionEditor({
    rows,
    errors,
    empty,
    groups,
    attributes = [],
    readOnly = false,
}: {
    rows: ConditionRows;
    errors: Errors;
    empty: ReactNode;
    groups?: GroupSummary[];
    attributes?: Attribute[];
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
                        groups={groups}
                        attributes={attributes}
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
