import { useState } from 'react';
import { Description, ErrorMessage, Field, Label } from '@/components/catalyst/fieldset';
import { Input } from '@/components/catalyst/input';
import { Switch, SwitchField } from '@/components/catalyst/switch';
import { Textarea } from '@/components/catalyst/textarea';
import type { ValueType } from '@/types';

const initial: Record<ValueType, string> = {
    boolean: 'false',
    string: '',
    number: '0',
    json: '{}',
};

type Naming = { name: string; label: string; when: string };

function BooleanInput({ start, error, name, label, when }: Naming & { start: boolean; error?: string }) {
    const [checked, setChecked] = useState(start);

    return (
        <SwitchField>
            <Label>{label}</Label>
            <Description>
                Serves {checked ? 'true' : 'false'} {when}.
            </Description>
            <Switch checked={checked} onChange={setChecked} />
            <input type="hidden" name={name} value={checked ? 'true' : 'false'} />
            {error && <ErrorMessage>{error}</ErrorMessage>}
        </SwitchField>
    );
}

// Key it by type, so switching types starts the new input from that type's own default. A rule's
// form reuses it for the value to serve, with its own name, label and wording.
export function DefaultValueInput({
    type,
    start,
    error,
    name = 'default_value',
    label = 'Default value',
    when = 'when no rule matches',
}: { type: ValueType; start?: string; error?: string } & Partial<Naming>) {
    const value = start ?? initial[type];

    if (type === 'boolean') {
        return <BooleanInput start={value === 'true'} error={error} name={name} label={label} when={when} />;
    }

    return (
        <Field>
            <Label>{label}</Label>
            <Description>Served {when}.</Description>
            {type === 'json' ? (
                <Textarea name={name} defaultValue={value} rows={6} className="font-mono" invalid={Boolean(error)} />
            ) : (
                <Input
                    name={name}
                    type={type === 'number' ? 'number' : 'text'}
                    step={type === 'number' ? 'any' : undefined}
                    defaultValue={value}
                    invalid={Boolean(error)}
                />
            )}
            {error && <ErrorMessage>{error}</ErrorMessage>}
        </Field>
    );
}
