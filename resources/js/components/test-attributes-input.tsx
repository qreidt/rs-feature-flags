import clsx from 'clsx';
import { Fragment, useState } from 'react';
import { Description, ErrorMessage, Field, Label } from '@/components/catalyst/fieldset';
import { Input } from '@/components/catalyst/input';
import { Select } from '@/components/catalyst/select';
import { Code, Text } from '@/components/catalyst/text';
import { Textarea } from '@/components/catalyst/textarea';
import { attributesFromFields, fieldsFromAttributes, type TestFields } from '@/lib/test-attributes';
import type { Attribute } from '@/types';

const PLACEHOLDER = '{"country": "BR", "plan": "pro"}';

type Mode = 'fields' | 'json';

/** A JSON object's keys and values, or null for anything else. Blank text is an empty object. */
function parseObject(text: string): Record<string, unknown> | null {
    if (text.trim() === '') {
        return {};
    }

    try {
        const value: unknown = JSON.parse(text);

        return typeof value === 'object' && value !== null && !Array.isArray(value)
            ? (value as Record<string, unknown>)
            : null;
    } catch {
        return null;
    }
}

function ModeTabs({ mode, onChange }: { mode: Mode; onChange: (mode: Mode) => void }) {
    const tabs: [Mode, string][] = [
        ['fields', 'Fields'],
        ['json', 'Edit as JSON'],
    ];

    return (
        <div
            role="tablist"
            aria-label="Enter attributes as"
            className="flex gap-6 border-b border-zinc-950/10 dark:border-white/10"
        >
            {tabs.map(([value, label]) => (
                <button
                    key={value}
                    type="button"
                    role="tab"
                    aria-selected={mode === value}
                    onClick={() => onChange(value)}
                    className={clsx(
                        '-mb-px border-b-2 py-2 text-base/6 font-medium sm:text-sm/6',
                        mode === value
                            ? 'border-zinc-950 text-zinc-950 dark:border-white dark:text-white'
                            : 'border-transparent text-zinc-500 hover:text-zinc-700 dark:text-zinc-400 dark:hover:text-zinc-200',
                    )}
                >
                    {label}
                </button>
            ))}
        </div>
    );
}

function AttributeInput({
    attribute,
    value,
    onChange,
}: {
    attribute: Attribute;
    value: string;
    onChange: (value: string) => void;
}) {
    switch (attribute.data_type) {
        case 'boolean':
        case 'enum':
            return (
                <Select value={value} onChange={(event) => onChange(event.target.value)}>
                    <option value="">Not set</option>
                    {(attribute.data_type === 'boolean' ? ['true', 'false'] : attribute.enum_values).map((choice) => (
                        <option key={choice} value={choice}>
                            {choice}
                        </option>
                    ))}
                </Select>
            );
        case 'number':
            return (
                <Input
                    type="number"
                    step="any"
                    inputMode="decimal"
                    value={value}
                    onChange={(event) => onChange(event.target.value)}
                />
            );
        case 'string':
            return <Input value={value} autoComplete="off" onChange={(event) => onChange(event.target.value)} />;
    }
}

/** "`plan_tier`, `beta`", for the keys the fields can't hold. */
function KeyList({ keys }: { keys: string[] }) {
    return keys.map((key, index) => (
        <Fragment key={key}>
            {index > 0 && ', '}
            <Code>{key}</Code>
        </Fragment>
    ));
}

/**
 * One field per declared attribute, and "Edit as JSON" for the keys the schema lacks. The fields send
 * only what they hold; keys the JSON had that no field can show wait in `left` until it opens again.
 */
function TypedAttributes({ attributes, error, onModeChange }: TestAttributesInputProps) {
    const [mode, setMode] = useState<Mode>('fields');
    const [fields, setFields] = useState<TestFields>({});
    const [left, setLeft] = useState<Record<string, unknown>>({});
    const [text, setText] = useState('');
    const [unread, setUnread] = useState(false);
    const sent = attributesFromFields(attributes, fields);
    // A field's value wins over a key of the same name left from the JSON.
    const leftOver = Object.fromEntries(Object.entries(left).filter(([key]) => !(key in sent)));
    const leftKeys = Object.keys(leftOver);

    function change(next: Mode) {
        if (next === mode) {
            return;
        }

        if (next === 'json') {
            const object = { ...sent, ...leftOver };
            setText(Object.keys(object).length > 0 ? JSON.stringify(object, null, 2) : '');
            setUnread(false);
        } else {
            const object = parseObject(text);

            if (object !== null) {
                const read = fieldsFromAttributes(attributes, object);
                setFields(read.fields);
                setLeft(read.left);
            }

            setUnread(object === null);
        }

        setMode(next);
        onModeChange?.();
    }

    return (
        <div>
            <ModeTabs mode={mode} onChange={change} />
            {mode === 'fields' ? (
                <div className="mt-6">
                    <input type="hidden" name="attributes" value={JSON.stringify(sent)} />
                    <div className="grid gap-6 sm:grid-cols-2">
                        {attributes.map((attribute) => (
                            <Field key={attribute.key}>
                                <Label>
                                    <span className="font-mono">{attribute.key}</span>{' '}
                                    <span className="font-normal text-zinc-500 dark:text-zinc-400">
                                        {attribute.data_type}
                                    </span>
                                </Label>
                                {attribute.description && <Description>{attribute.description}</Description>}
                                <AttributeInput
                                    attribute={attribute}
                                    value={fields[attribute.key] ?? ''}
                                    onChange={(value) => setFields({ ...fields, [attribute.key]: value })}
                                />
                            </Field>
                        ))}
                    </div>
                    {unread && <Text className="mt-6">That isn't a JSON object, so the fields kept their values.</Text>}
                    {leftKeys.length > 0 && (
                        <Text className="mt-6">
                            Left in the JSON: <KeyList keys={leftKeys} />. Edit as JSON to send{' '}
                            {leftKeys.length === 1 ? 'it' : 'them'}.
                        </Text>
                    )}
                    {error && <p className="mt-6 text-base/6 text-red-600 sm:text-sm/6 dark:text-red-500">{error}</p>}
                </div>
            ) : (
                <Field className="mt-6">
                    <Label>Attributes</Label>
                    <Description>Filled from the fields. Add any keys the schema doesn't declare.</Description>
                    <Textarea
                        name="attributes"
                        rows={6}
                        className="font-mono"
                        placeholder={PLACEHOLDER}
                        value={text}
                        onChange={(event) => setText(event.target.value)}
                        invalid={Boolean(error)}
                    />
                    {error && <ErrorMessage>{error}</ErrorMessage>}
                </Field>
            )}
        </div>
    );
}

type TestAttributesInputProps = {
    attributes: Attribute[];
    error?: string;
    /** The server's error belongs to the input it came from, so switching tabs should clear it. */
    onModeChange?: () => void;
};

/**
 * Test attributes' input, posted as `attributes`. With a schema, a typed field per attribute and a
 * JSON tab for the rest; without one, v1's textarea.
 */
export function TestAttributesInput({ attributes, error, onModeChange }: TestAttributesInputProps) {
    if (attributes.length > 0) {
        return <TypedAttributes attributes={attributes} error={error} onModeChange={onModeChange} />;
    }

    return (
        <Field>
            <Label>Attributes</Label>
            <Textarea
                name="attributes"
                rows={4}
                className="font-mono"
                placeholder={PLACEHOLDER}
                invalid={Boolean(error)}
            />
            {error && <ErrorMessage>{error}</ErrorMessage>}
        </Field>
    );
}
