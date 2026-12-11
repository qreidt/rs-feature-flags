import type { ReactNode } from 'react';
import { Description, ErrorMessage, Field, Label } from '@/components/catalyst/fieldset';
import { Select } from '@/components/catalyst/select';
import { TextLink } from '@/components/catalyst/text';
import type { Attribute } from '@/types';

/**
 * A select of the schema's identifier attributes, for a rollout's "Bucket users by" and an ID group's
 * attribute. It starts at `start`, else `id`, else the first. A saved name that isn't an identifier
 * stays as one more option, so the form reads as saved and the server names the problem.
 */
export function IdentifierField({
    name,
    label,
    description,
    attributes,
    start,
    error,
}: {
    name: string;
    label: string;
    description: ReactNode;
    attributes: Attribute[];
    start?: string;
    error?: string;
}) {
    const identifiers = attributes.filter((attribute) => attribute.identifier);
    const initial = start ?? (identifiers.find((attribute) => attribute.key === 'id') ?? identifiers[0])?.key ?? '';
    const stray = initial !== '' && !identifiers.some((attribute) => attribute.key === initial);
    const strayReason = attributes.some((attribute) => attribute.key === initial)
        ? 'not an identifier'
        : 'not in the schema';

    return (
        <Field>
            <Label>{label}</Label>
            <Description>
                {identifiers.length > 0 ? (
                    description
                ) : (
                    <>
                        No attribute is an identifier yet. Mark one under{' '}
                        <TextLink href="/attributes">Attributes</TextLink>.
                    </>
                )}
            </Description>
            <Select name={name} defaultValue={initial} className="font-mono" required invalid={Boolean(error)}>
                <option value="" disabled>
                    Choose an identifier
                </option>
                {identifiers.map((attribute) => (
                    <option key={attribute.key} value={attribute.key}>
                        {attribute.key}
                    </option>
                ))}
                {stray && (
                    <option value={initial}>
                        {initial} · {strayReason}
                    </option>
                )}
            </Select>
            {error && <ErrorMessage>{error}</ErrorMessage>}
        </Field>
    );
}
