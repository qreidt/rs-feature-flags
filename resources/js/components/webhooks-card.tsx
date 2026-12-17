import { Card } from '@/components/card';
import { Badge } from '@/components/catalyst/badge';
import { Subheading } from '@/components/catalyst/heading';
import { Link } from '@/components/catalyst/link';
import { Text, TextLink } from '@/components/catalyst/text';
import { webhookLabel, webhookRetryText, webhookSentText } from '@/lib/dashboard';
import type { DashboardWebhook, WebhookStatus } from '@/types';

const statusColors = {
    healthy: 'lime',
    failing: 'red',
    gave_up: 'red',
    disabled: 'zinc',
    no_deliveries: 'zinc',
} as const satisfies Record<WebhookStatus['kind'], string>;

/** The webhooks that hear the environment shown, and whether their deliveries get through. */
export function WebhooksCard({ environment, webhooks }: { environment: string; webhooks: DashboardWebhook[] }) {
    return (
        <Card className="py-5">
            <Subheading>Webhooks</Subheading>
            <Text>
                The webhooks that hear about <span className="font-mono">{environment}</span>.
            </Text>
            {webhooks.length === 0 ? (
                <Text className="mt-4">
                    No webhook hears it. <TextLink href="/webhooks/create">Create a webhook</TextLink>.
                </Text>
            ) : (
                <ul className="mt-3 divide-y divide-zinc-950/5 dark:divide-white/5">
                    {webhooks.map((webhook) => {
                        const retry = webhookRetryText(webhook.status);

                        return (
                            <li key={webhook.id} className="py-3">
                                <div className="flex items-start justify-between gap-4">
                                    <Link
                                        href={`/webhooks/${webhook.id}`}
                                        className="min-w-0 truncate text-sm/6 font-medium text-zinc-950 hover:underline dark:text-white"
                                    >
                                        {webhook.name}
                                    </Link>
                                    <Badge color={statusColors[webhook.status.kind]} className="shrink-0">
                                        {webhookLabel(webhook.status)}
                                    </Badge>
                                </div>
                                <p className="mt-1 text-sm/5 text-zinc-500 dark:text-zinc-400">
                                    {webhook.environment_id === null ? 'Every environment' : 'Only this environment'}
                                    {' · '}
                                    {webhookSentText(webhook.sent, webhook.delivered)}
                                </p>
                                {retry && <p className="mt-1 text-sm/5 text-red-700 dark:text-red-400">{retry}</p>}
                            </li>
                        );
                    })}
                </ul>
            )}
        </Card>
    );
}
