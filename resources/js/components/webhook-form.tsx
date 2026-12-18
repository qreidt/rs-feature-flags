import { Form } from '@inertiajs/react';
import { Button } from '@/components/catalyst/button';
import { Checkbox, CheckboxField, CheckboxGroup } from '@/components/catalyst/checkbox';
import { Description, ErrorMessage, Field, FieldGroup, Fieldset, Label, Legend } from '@/components/catalyst/fieldset';
import { Input } from '@/components/catalyst/input';
import { Select } from '@/components/catalyst/select';
import { Switch, SwitchField } from '@/components/catalyst/switch';
import { Text } from '@/components/catalyst/text';
import type { Environment, Webhook, WebhookEvent } from '@/types';

/** What each event means to whoever receives it. */
export const eventDescriptions: Record<WebhookEvent, string> = {
    'flags.published': 'A published revision changed a flag in the environment.',
    'saved_group.updated': 'A saved group was created, changed or deleted.',
};

/** The create and edit forms for a webhook. Without `webhook` it creates, enabled and hearing publishes. */
export function WebhookForm({
    webhook,
    environments,
    events,
    action,
    method,
    submitLabel,
    cancelHref,
}: {
    webhook?: Webhook;
    environments: Environment[];
    events: WebhookEvent[];
    action: string;
    method: 'post' | 'put';
    submitLabel: string;
    cancelHref: string;
}) {
    const heard = webhook?.events ?? ['flags.published'];

    return (
        <Form action={action} method={method} className="mt-10 max-w-xl">
            {({ errors, processing }) => (
                <>
                    <Fieldset>
                        <FieldGroup>
                            <Field>
                                <Label>Name</Label>
                                <Description>What listens, such as a deploy bot or a cache purge.</Description>
                                <Input
                                    name="name"
                                    defaultValue={webhook?.name}
                                    autoComplete="off"
                                    autoFocus={!webhook}
                                    required
                                    maxLength={100}
                                    invalid={Boolean(errors.name)}
                                />
                                {errors.name && <ErrorMessage>{errors.name}</ErrorMessage>}
                            </Field>
                            <Field>
                                <Label>URL</Label>
                                <Description>
                                    Where deliveries are posted. It must use https, except http://localhost and
                                    http://127.0.0.1 for local work.
                                </Description>
                                <Input
                                    name="url"
                                    type="url"
                                    defaultValue={webhook?.url}
                                    className="font-mono"
                                    autoComplete="off"
                                    placeholder="https://"
                                    required
                                    maxLength={2048}
                                    invalid={Boolean(errors.url)}
                                />
                                {errors.url && <ErrorMessage>{errors.url}</ErrorMessage>}
                            </Field>
                            <Field>
                                <Label>Environment</Label>
                                <Description>Only changes there reach it.</Description>
                                <Select
                                    name="environment_id"
                                    defaultValue={webhook?.environment_id ?? ''}
                                    invalid={Boolean(errors.environment_id)}
                                >
                                    <option value="">All environments</option>
                                    {environments.map((environment) => (
                                        <option key={environment.id} value={environment.id}>
                                            {environment.key}
                                        </option>
                                    ))}
                                </Select>
                                {errors.environment_id && <ErrorMessage>{errors.environment_id}</ErrorMessage>}
                            </Field>
                        </FieldGroup>
                    </Fieldset>
                    <Fieldset className="mt-8">
                        <Legend>Events</Legend>
                        <Text>What it hears about.</Text>
                        <CheckboxGroup>
                            {events.map((event) => (
                                <CheckboxField key={event}>
                                    <Checkbox name="events[]" value={event} defaultChecked={heard.includes(event)} />
                                    <Label className="font-mono">{event}</Label>
                                    <Description>{eventDescriptions[event]}</Description>
                                </CheckboxField>
                            ))}
                        </CheckboxGroup>
                        {/* Not an ErrorMessage: that needs a Field around it, and this is about all of them. */}
                        {errors.events && (
                            <p role="alert" className="mt-3 text-base/6 text-red-600 sm:text-sm/6 dark:text-red-500">
                                {errors.events}
                            </p>
                        )}
                    </Fieldset>
                    <Fieldset className="mt-8">
                        <SwitchField>
                            <Label>Enabled</Label>
                            <Description>
                                A disabled webhook keeps its settings and secret, and gets nothing.
                            </Description>
                            <Switch name="enabled" defaultChecked={webhook?.enabled ?? true} />
                        </SwitchField>
                    </Fieldset>
                    <div className="mt-10 flex justify-end gap-4">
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
