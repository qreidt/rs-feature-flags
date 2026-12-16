import { useState } from 'react';
import { ErrorMessage, Field, Label } from '@/components/catalyst/fieldset';
import { Input, InputGroup } from '@/components/catalyst/input';
import { percentageOf } from '@/lib/targeting-rules';

type PercentageInputProps = {
    /** What was typed, which may not be a percentage. The server refuses it then. */
    value: string;
    onChange: (text: string) => void;
    invalid: boolean;
    'aria-label'?: string;
};

/** A rollout's percentage as text, with its % sign. */
export function PercentageInput({ value, onChange, ...props }: PercentageInputProps) {
    return (
        <div className="w-21 shrink-0">
            <InputGroup>
                <Input
                    name="rollout_percentage"
                    value={value}
                    onChange={({ target }) => onChange(target.value)}
                    inputMode="numeric"
                    autoComplete="off"
                    {...props}
                />
                <span data-slot="icon" className="text-center text-base/5 sm:text-sm/4">
                    %
                </span>
            </InputGroup>
        </div>
    );
}

/** The percentage with a slider beside it. Text that isn't a percentage leaves the slider where it was. */
export function PercentageField({ start, error }: { start: number; error?: string }) {
    const [text, setText] = useState(String(start));
    const [slider, setSlider] = useState(start);

    const type = (typed: string) => {
        setText(typed);
        setSlider((current) => percentageOf(typed) ?? current);
    };

    return (
        <Field>
            <Label>Percentage</Label>
            <div data-slot="control" className="flex items-center gap-4">
                <input
                    type="range"
                    min={0}
                    max={100}
                    value={slider}
                    onChange={({ target }) => type(target.value)}
                    aria-label="Percentage"
                    className="h-6 min-w-0 flex-1 rounded-sm accent-zinc-900 outline-blue-500 focus-visible:outline-2 focus-visible:outline-offset-2 dark:accent-white"
                />
                <PercentageInput value={text} onChange={type} invalid={Boolean(error)} />
            </div>
            {error && <ErrorMessage>{error}</ErrorMessage>}
        </Field>
    );
}
