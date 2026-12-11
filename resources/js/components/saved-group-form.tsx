import { Form } from '@inertiajs/react';
import { useState } from 'react';
import { Button } from '@/components/catalyst/button';
import { Description, ErrorMessage, Field, FieldGroup, Fieldset, Label, Legend } from '@/components/catalyst/fieldset';
import { Input } from '@/components/catalyst/input';
import { Select } from '@/components/catalyst/select';
import { Code, Text } from '@/components/catalyst/text';
import { Textarea } from '@/components/catalyst/textarea';
import { ConditionEditor, useConditionRows } from '@/components/condition-editor';
import { IdentifierField } from '@/components/identifier-field';
import { groupSize, idsFromText, MAX_IDS } from '@/lib/saved-groups';
import type { Attribute, GroupKind, SavedGroup } from '@/types';

const kinds: [GroupKind, string][] = [
    ['ids', 'ID list'],
    ['conditions', 'Conditions'],
];

/**
 * The create and edit forms for a group. Without `group` it creates, and the key and kind are
 * inputs; with one they're fixed. `attributes` is the schema: with some, an ID group picks an
 * identifier and conditions pick declared attributes. `readOnly` is for viewers: every field
 * disabled, no buttons.
 */
export function SavedGroupForm({
    group,
    action,
    method,
    submitLabel,
    attributes,
    readOnly = false,
}: {
    group?: SavedGroup;
    action: string;
    method: 'post' | 'put';
    submitLabel: string;
    attributes: Attribute[];
    readOnly?: boolean;
}) {
    const [kind, setKind] = useState<GroupKind>(group?.kind ?? 'ids');
    const [idsText, setIdsText] = useState(group?.ids.join('\n') ?? '');
    const conditionRows = useConditionRows(group?.kind === 'conditions' ? group.conditions : undefined);
    const idCount = idsFromText(idsText).length;

    return (
        <Form
            action={action}
            method={method}
            transform={(data) => (kind === 'conditions' ? { ...data, conditions: conditionRows.toConditions() } : data)}
            className="mt-10 max-w-3xl"
        >
            {({ errors, processing }) => (
                <>
                    <Fieldset disabled={readOnly} className="max-w-xl">
                        <FieldGroup>
                            {group ? (
                                <Field disabled>
                                    <Label>Key</Label>
                                    <Description>Fixed when the group was created. Rules name it by this.</Description>
                                    <Input value={group.key} className="font-mono" readOnly />
                                </Field>
                            ) : (
                                <Field>
                                    <Label>Key</Label>
                                    <Description>
                                        Lowercase letters, digits, dashes, underscores and dots, starting with a letter.
                                        Rules name the group by it, so it can't change later.
                                    </Description>
                                    <Input
                                        name="key"
                                        className="font-mono"
                                        autoComplete="off"
                                        required
                                        maxLength={64}
                                        placeholder="beta-testers"
                                        invalid={Boolean(errors.key)}
                                    />
                                    {errors.key && <ErrorMessage>{errors.key}</ErrorMessage>}
                                </Field>
                            )}
                            <Field>
                                <Label>Name</Label>
                                <Input
                                    name="name"
                                    defaultValue={group?.name}
                                    autoComplete="off"
                                    required
                                    maxLength={100}
                                    placeholder="Beta testers"
                                    invalid={Boolean(errors.name)}
                                />
                                {errors.name && <ErrorMessage>{errors.name}</ErrorMessage>}
                            </Field>
                            <Field>
                                <Label>Description</Label>
                                <Description>Optional. Who is in it, and why.</Description>
                                <Textarea
                                    name="description"
                                    defaultValue={group?.description ?? ''}
                                    rows={2}
                                    invalid={Boolean(errors.description)}
                                />
                                {errors.description && <ErrorMessage>{errors.description}</ErrorMessage>}
                            </Field>
                            <Field disabled={Boolean(group)}>
                                <Label>Kind</Label>
                                <Description>
                                    An ID list names users one by one. Conditions describe them, as a rule does. It
                                    can't change later.
                                </Description>
                                <Select
                                    name={group ? undefined : 'kind'}
                                    value={kind}
                                    onChange={(event) => setKind(event.target.value as GroupKind)}
                                    invalid={Boolean(errors.kind)}
                                >
                                    {kinds.map(([value, words]) => (
                                        <option key={value} value={value}>
                                            {words}
                                        </option>
                                    ))}
                                </Select>
                                {errors.kind && <ErrorMessage>{errors.kind}</ErrorMessage>}
                            </Field>
                        </FieldGroup>
                    </Fieldset>
                    {kind === 'ids' ? (
                        <Fieldset disabled={readOnly} className="mt-10 max-w-xl">
                            <Legend>Members</Legend>
                            <FieldGroup>
                                {attributes.length > 0 ? (
                                    <IdentifierField
                                        name="attribute"
                                        label="Attribute"
                                        description="The identifier these IDs are compared with."
                                        attributes={attributes}
                                        start={group?.kind === 'ids' ? group.attribute : undefined}
                                        error={errors.attribute}
                                    />
                                ) : (
                                    <Field>
                                        <Label>Attribute</Label>
                                        <Description>
                                            The user attribute these IDs are compared with, such as <Code>id</Code> or{' '}
                                            <Code>account_id</Code>.
                                        </Description>
                                        <Input
                                            name="attribute"
                                            defaultValue={group?.attribute ?? 'id'}
                                            className="font-mono"
                                            autoComplete="off"
                                            required
                                            maxLength={64}
                                            invalid={Boolean(errors.attribute)}
                                        />
                                        {errors.attribute && <ErrorMessage>{errors.attribute}</ErrorMessage>}
                                    </Field>
                                )}
                                <Field>
                                    <Label>IDs</Label>
                                    <Description>
                                        One per line, or separated by commas. Spaces, blank lines and repeats are
                                        dropped on save.
                                    </Description>
                                    <Textarea
                                        name="ids"
                                        value={idsText}
                                        onChange={(event) => setIdsText(event.target.value)}
                                        rows={8}
                                        className="font-mono"
                                        invalid={Boolean(errors.ids) || idCount > MAX_IDS}
                                    />
                                    <Text
                                        aria-live="polite"
                                        className={idCount > MAX_IDS ? 'text-red-600! dark:text-red-500!' : undefined}
                                    >
                                        {groupSize({ kind: 'ids', id_count: idCount, condition_count: 0 })}, at most{' '}
                                        {MAX_IDS.toLocaleString('en-US')}.
                                    </Text>
                                    {errors.ids && <ErrorMessage>{errors.ids}</ErrorMessage>}
                                </Field>
                            </FieldGroup>
                        </Fieldset>
                    ) : (
                        <Fieldset disabled={readOnly} className="mt-10">
                            <Legend>Conditions</Legend>
                            <Text>A user is in the group when every condition matches.</Text>
                            <ConditionEditor
                                rows={conditionRows}
                                errors={errors}
                                attributes={attributes}
                                empty="No conditions. A group needs at least one, or it would match everyone."
                                readOnly={readOnly}
                            />
                        </Fieldset>
                    )}
                    {!readOnly && (
                        <div className="mt-10 flex max-w-xl justify-end gap-4">
                            <Button plain href="/saved-groups">
                                Cancel
                            </Button>
                            <Button type="submit" disabled={processing}>
                                {submitLabel}
                            </Button>
                        </div>
                    )}
                </>
            )}
        </Form>
    );
}
