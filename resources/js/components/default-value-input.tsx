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

function BooleanInput({ start, error }: { start: boolean; error?: string }) {
    const [checked, setChecked] = useState(start);

    return (
        <SwitchField>
            <Label>Default value</Label>
            <Description>Serves {checked ? 'true' : 'false'} when no rule matches.</Description>
            <Switch checked={checked} onChange={setChecked} />
            <input type="hidden" name="default_value" value={checked ? 'true' : 'false'} />
            {error && <ErrorMessage>{error}</ErrorMessage>}
        </SwitchField>
    );
}

// Key it by type, so switching types starts the new input from that type's own default.
export function DefaultValueInput({ type, start, error }: { type: ValueType; start?: string; error?: string }) {
    const value = start ?? initial[type];

    if (type === 'boolean') {
        return <BooleanInput start={value === 'true'} error={error} />;
    }

    return (
        <Field>
            <Label>Default value</Label>
            <Description>Served when no rule matches.</Description>
            {type === 'json' ? (
                <Textarea
                    name="default_value"
                    defaultValue={value}
                    rows={6}
                    className="font-mono"
                    invalid={Boolean(error)}
                />
            ) : (
                <Input
                    name="default_value"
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
