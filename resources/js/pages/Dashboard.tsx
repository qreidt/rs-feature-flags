import { CheckCircleIcon, MinusCircleIcon, PlusIcon } from '@heroicons/react/16/solid';
import { FlagIcon, Square3Stack3DIcon } from '@heroicons/react/24/outline';
import { Head, router, usePage } from '@inertiajs/react';
import clsx from 'clsx';
import { Card } from '@/components/card';
import { Button } from '@/components/catalyst/button';
import { Label } from '@/components/catalyst/fieldset';
import { Subheading } from '@/components/catalyst/heading';
import { Switch, SwitchField } from '@/components/catalyst/switch';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/catalyst/table';
import { Text } from '@/components/catalyst/text';
import { DashboardTiles } from '@/components/dashboard-tiles';
import { EmptyState } from '@/components/empty-state';
import { EnvironmentCards } from '@/components/environment-cards';
import { FlagTypeBadge } from '@/components/flag-type-badge';
import { HourlyChart } from '@/components/hourly-chart';
import { PageHeader } from '@/components/page-header';
import { Paginator } from '@/components/paginator';
import { ReadersCard } from '@/components/readers-card';
import { WebhooksCard } from '@/components/webhooks-card';
import AppLayout from '@/layouts/app-layout';
import { type DashboardFilter, dashboardHref, elsewhereText, stateText } from '@/lib/dashboard';
import type {
    DashboardFlag,
    DashboardWebhook,
    DashboardTiles as Tiles,
    EnvironmentSummary,
    HourlyPoint,
    Paginator as PaginatorData,
    Reader,
} from '@/types';

const date = new Intl.DateTimeFormat('en', { dateStyle: 'medium' });

function flagCount(count: number): string {
    return count === 1 ? '1 flag' : `${count} flags`;
}

/** The newest request any of them made, null before the first. */
function lastRequest(readers: Reader[]): string | null {
    const times = readers.flatMap((reader) => (reader.last_used_at ? [reader.last_used_at] : []));

    return times.reduce<string | null>(
        (newest, time) => (newest === null || Date.parse(time) > Date.parse(newest) ? time : newest),
        null,
    );
}

/** What the flag serves in the environment shown, and whether a draft would change it. */
function StateCell({ flag }: { flag: DashboardFlag }) {
    const { state } = flag;
    const on = state.kind !== 'off';

    return (
        <div className="flex flex-col items-start gap-1.5">
            <span
                className={clsx(
                    'inline-flex items-center gap-1.5',
                    on ? 'text-zinc-950 dark:text-white' : 'text-zinc-500 dark:text-zinc-400',
                )}
            >
                {on ? (
                    <CheckCircleIcon className="size-4 fill-green-600 dark:fill-green-500" />
                ) : (
                    <MinusCircleIcon className="size-4 fill-zinc-400 dark:fill-zinc-500" />
                )}
                {stateText(state)}
            </span>
            {state.kind === 'rollout' && state.count === 1 && (
                <span
                    aria-hidden="true"
                    className="h-1.5 w-22 overflow-hidden rounded-full bg-zinc-950/10 dark:bg-white/10"
                >
                    <span
                        className="block h-full rounded-full bg-zinc-950 dark:bg-white"
                        style={{ width: `${state.percent}%` }}
                    />
                </span>
            )}
            {flag.draft_open && (
                <span className="inline-flex items-center gap-1.5 text-xs/5 font-medium text-amber-700 dark:text-amber-400">
                    <span aria-hidden="true" className="size-1.5 rounded-full bg-amber-500" />
                    Draft open
                </span>
            )}
        </div>
    );
}

type FlagsCardProps = {
    environment: string;
    flags: PaginatorData<DashboardFlag>;
    totalFlags: number;
    filter: DashboardFilter;
};

function FlagsCard({ environment, flags, totalFlags, filter }: FlagsCardProps) {
    const differs = filter.differs !== null;
    const showDiffering = (checked: boolean) =>
        router.get(dashboardHref({ ...filter, differs: checked ? '1' : null }), {}, { preserveScroll: true });

    return (
        <>
            <Card className="relative overflow-hidden">
                <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-3 py-4">
                    <div>
                        <Subheading>
                            Flags in <span className="font-mono">{environment}</span>
                        </Subheading>
                        <Text>
                            {differs
                                ? `${flags.total} of ${flagCount(totalFlags)} read differently elsewhere`
                                : `${flagCount(totalFlags)}, compared with the other environments`}
                        </Text>
                    </div>
                    <SwitchField className="max-w-64">
                        <Label>Only flags that differ</Label>
                        <Switch checked={differs} onChange={showDiffering} />
                    </SwitchField>
                </div>
                {flags.total === 0 ? (
                    <div className="border-t border-zinc-950/5 py-10 text-center dark:border-white/5">
                        <Text>Every flag reads the same in every environment.</Text>
                        <Button outline className="mt-4" href={dashboardHref({ ...filter, differs: null })}>
                            Show all flags
                        </Button>
                    </div>
                ) : (
                    <Table
                        bleed
                        className="border-t border-zinc-950/5 [&_tbody>tr:last-child>td]:border-b-0 dark:border-white/5"
                    >
                        <TableHead>
                            <TableRow>
                                <TableHeader>Flag</TableHeader>
                                <TableHeader>State</TableHeader>
                                <TableHeader>Elsewhere</TableHeader>
                                <TableHeader>Last change</TableHeader>
                            </TableRow>
                        </TableHead>
                        <TableBody>
                            {flags.data.map((flag) => (
                                <TableRow key={flag.key} href={`/flags/${flag.key}`} title={flag.key}>
                                    <TableCell className="align-top">
                                        <div className="font-mono font-medium">{flag.key}</div>
                                        <div className="mt-1 flex items-center gap-2">
                                            <FlagTypeBadge type={flag.value_type} />
                                            {flag.project && (
                                                <span className="text-zinc-500 dark:text-zinc-400">
                                                    {flag.project.name}
                                                </span>
                                            )}
                                        </div>
                                    </TableCell>
                                    <TableCell className="align-top">
                                        <StateCell flag={flag} />
                                    </TableCell>
                                    <TableCell
                                        className={clsx(
                                            'min-w-48 align-top whitespace-normal',
                                            flag.elsewhere.length === 0 && 'text-zinc-500 dark:text-zinc-400',
                                        )}
                                    >
                                        {elsewhereText(flag.elsewhere)}
                                    </TableCell>
                                    <TableCell className="align-top text-zinc-500 dark:text-zinc-400">
                                        {date.format(new Date(flag.updated_at))}
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                )}
            </Card>
            <Paginator paginator={flags} className="mt-6" />
        </>
    );
}

function NoEnvironments() {
    const { can } = usePage().props.auth;

    return (
        <EmptyState
            className="mt-8"
            icon={Square3Stack3DIcon}
            title="No environments yet"
            description="Flags are turned on per environment, and the dashboard shows one at a time."
            action={
                can.manage_environments ? (
                    <Button href="/environments/create">Create environment</Button>
                ) : (
                    <Button outline href="/environments">
                        Go to environments
                    </Button>
                )
            }
        />
    );
}

type DashboardProps = {
    environments: EnvironmentSummary[];
    /** The key of the environment shown, null when there are none. */
    environment: string | null;
    total_flags: number;
    /** The numbers about the environment shown, null when there are no environments. */
    tiles: Tiles | null;
    /** The shown environment's requests in each of the last 24 hours, oldest first. */
    hourly: HourlyPoint[] | null;
    /** What reads the environment shown, null when there are no environments. */
    readers: Reader[] | null;
    /** The webhooks that hear the environment shown. Admins only: the key is missing for others. */
    webhooks?: DashboardWebhook[];
    /** The shown environment's flags, null when there are no environments. */
    flags: PaginatorData<DashboardFlag> | null;
    filter: DashboardFilter;
};

export default function Dashboard({
    environments,
    environment,
    total_flags,
    tiles,
    hourly,
    readers,
    webhooks,
    flags,
    filter,
}: DashboardProps) {
    const { can } = usePage().props.auth;
    const shown = environments.find((summary) => summary.key === environment);
    const create = can.manage_flags && (
        <Button href="/flags/create">
            <PlusIcon />
            Create flag
        </Button>
    );

    return (
        <>
            <Head title="Dashboard" />
            <PageHeader
                title="Dashboard"
                description={
                    shown && total_flags > 0
                        ? `${shown.flags_on} of ${flagCount(total_flags)} are on in ${shown.key}.`
                        : undefined
                }
                action={create}
            />
            {!shown || !tiles || !hourly || !readers || !flags ? (
                <NoEnvironments />
            ) : (
                <>
                    <div className="mt-8">
                        <EnvironmentCards
                            environments={environments}
                            current={shown.key}
                            totalFlags={total_flags}
                            href={(summary) => dashboardHref({ environment: summary.key, differs: filter.differs })}
                        />
                    </div>
                    <DashboardTiles
                        environment={shown}
                        totalFlags={total_flags}
                        tiles={tiles}
                        hourly={hourly}
                        lastRequest={lastRequest(readers)}
                    />
                    {/* The table needs the width, so the side cards move beside it only on the widest screens... */}
                    <div className="mt-8 grid gap-6 2xl:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
                        <div className="min-w-0">
                            {total_flags === 0 ? (
                                <EmptyState
                                    icon={FlagIcon}
                                    title="No flags yet"
                                    description="Create a flag to turn a feature on or off without a deploy."
                                    action={create}
                                />
                            ) : (
                                <FlagsCard
                                    environment={shown.key}
                                    flags={flags}
                                    totalFlags={total_flags}
                                    filter={filter}
                                />
                            )}
                        </div>
                        <div className="grid content-start gap-6 lg:grid-cols-2 2xl:grid-cols-1">
                            <HourlyChart environment={shown.key} points={hourly} />
                            <ReadersCard environment={shown.key} readers={readers} />
                            {webhooks && <WebhooksCard environment={shown.key} webhooks={webhooks} />}
                        </div>
                    </div>
                </>
            )}
        </>
    );
}

Dashboard.layout = AppLayout;
