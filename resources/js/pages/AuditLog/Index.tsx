import { ClockIcon } from '@heroicons/react/24/outline';
import { Head, router } from '@inertiajs/react';
import { Select } from '@/components/catalyst/select';
import { Code, Text, TextLink } from '@/components/catalyst/text';
import { Card } from '@/components/card';
import { EmptyState } from '@/components/empty-state';
import { EventSentence } from '@/components/event-sentence';
import { PageHeader } from '@/components/page-header';
import { Paginator } from '@/components/paginator';
import AppLayout from '@/layouts/app-layout';
import { describeEvent, subjectTypes } from '@/lib/audit-events';
import type { AuditEvent, Paginator as PaginatorData, User } from '@/types';

const dateTime = new Intl.DateTimeFormat('en', { dateStyle: 'medium', timeStyle: 'short' });

type Filter = { user: number | null; subject: string | null; flag: string | null };

/** Navigates with one filter changed and the others kept; an empty one drops out of the URL. */
function visit(filter: Filter, change: Partial<Filter>) {
    const next = { ...filter, ...change };
    const query = Object.fromEntries(Object.entries(next).filter(([, value]) => value !== null && value !== ''));

    router.get('/audit-log', query);
}

type IndexProps = {
    events: PaginatorData<AuditEvent>;
    /** Event id to its subject's page, for subjects that still exist and you can open. */
    links: Record<string, string>;
    users: User[];
    filter: Filter;
};

export default function Index({ events, links, users, filter }: IndexProps) {
    const filtered = filter.user !== null || filter.subject !== null || filter.flag !== null;

    return (
        <>
            <Head title="Audit log" />
            <PageHeader title="Audit log" description="Every change made in the admin, newest first." />
            <div className="mt-6 flex flex-wrap gap-4">
                <div className="w-full sm:w-48">
                    <Select
                        aria-label="User"
                        value={filter.user ?? ''}
                        onChange={(event) =>
                            visit(filter, { user: event.target.value ? Number(event.target.value) : null })
                        }
                    >
                        <option value="">Everyone</option>
                        {users.map((user) => (
                            <option key={user.id} value={user.id}>
                                {user.name}
                            </option>
                        ))}
                    </Select>
                </div>
                <div className="w-full sm:w-48">
                    <Select
                        aria-label="Subject"
                        value={filter.subject ?? ''}
                        onChange={(event) => visit(filter, { subject: event.target.value || null })}
                    >
                        <option value="">All subjects</option>
                        {subjectTypes.map(([value, label]) => (
                            <option key={value} value={value}>
                                {label}
                            </option>
                        ))}
                    </Select>
                </div>
            </div>
            {filter.flag && (
                <Text className="mt-4">
                    Showing <Code>{filter.flag}</Code> only.{' '}
                    <TextLink
                        href="/audit-log"
                        onClick={(event) => (event.preventDefault(), visit(filter, { flag: null }))}
                    >
                        Show every flag
                    </TextLink>
                </Text>
            )}
            {events.data.length === 0 ? (
                <EmptyState
                    icon={ClockIcon}
                    className="mt-8"
                    title={filtered ? 'No events match' : 'Nothing recorded yet'}
                    description={
                        filtered
                            ? 'Try another user or subject.'
                            : 'Changes made in the admin show up here, newest first.'
                    }
                />
            ) : (
                <>
                    <Card className="mt-6">
                        <ul className="divide-y divide-zinc-950/5 dark:divide-white/5">
                            {events.data.map((event) => (
                                <li
                                    key={event.id}
                                    className="flex flex-col gap-1 py-3 text-base/6 text-zinc-950 sm:flex-row sm:items-baseline sm:justify-between sm:gap-6 sm:text-sm/6 dark:text-white"
                                >
                                    <span className="min-w-0 break-words">
                                        <EventSentence parts={describeEvent(event)} href={links[event.id]} />
                                    </span>
                                    <time
                                        dateTime={event.created_at}
                                        className="shrink-0 text-zinc-500 sm:text-sm/6 dark:text-zinc-400"
                                    >
                                        {dateTime.format(new Date(event.created_at))}
                                    </time>
                                </li>
                            ))}
                        </ul>
                    </Card>
                    <Paginator paginator={events} className="mt-6" />
                </>
            )}
        </>
    );
}

Index.layout = AppLayout;
