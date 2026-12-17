import { MagnifyingGlassIcon, PlusIcon } from '@heroicons/react/16/solid';
import { FlagIcon, FolderIcon, MagnifyingGlassIcon as SearchIcon, PencilSquareIcon } from '@heroicons/react/24/outline';
import { Head, router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { TableCard } from '@/components/card';
import { Button } from '@/components/catalyst/button';
import { Input, InputGroup } from '@/components/catalyst/input';
import { Select } from '@/components/catalyst/select';
import { TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/catalyst/table';
import { EmptyState } from '@/components/empty-state';
import { FlagTypeBadge } from '@/components/flag-type-badge';
import { LinkTabs } from '@/components/link-tabs';
import { PageHeader } from '@/components/page-header';
import { Paginator } from '@/components/paginator';
import AppLayout from '@/layouts/app-layout';
import { activeRules } from '@/lib/flag-environments';
import { type FlagFilter, flagsHref } from '@/lib/flag-filter';
import type { Flag, Paginator as PaginatorData, Project } from '@/types';

const date = new Intl.DateTimeFormat('en', { dateStyle: 'medium' });

/** Searches once typing pauses. The page stays mounted, so the field keeps its focus. */
function Search({ filter }: { filter: FlagFilter }) {
    const [text, setText] = useState(filter.search ?? '');

    useEffect(() => {
        if (text.trim() === (filter.search ?? '')) {
            return;
        }

        const timer = setTimeout(
            () => router.get(flagsHref({ ...filter, search: text }), {}, { preserveState: true, replace: true }),
            300,
        );

        return () => clearTimeout(timer);
    }, [text, filter]);

    return (
        <InputGroup>
            <MagnifyingGlassIcon />
            <Input
                type="search"
                aria-label="Search flags by key"
                placeholder="Search by key"
                autoComplete="off"
                maxLength={64}
                value={text}
                onChange={(event) => setText(event.target.value)}
            />
        </InputGroup>
    );
}

function ProjectFilter({ projects, filter }: { projects: Project[]; filter: FlagFilter }) {
    const known =
        filter.project === null || filter.project === 'none' || projects.some((p) => p.key === filter.project);

    return (
        <Select
            aria-label="Project"
            value={filter.project ?? ''}
            onChange={(event) => router.get(flagsHref({ ...filter, project: event.target.value }))}
        >
            <option value="">All projects</option>
            {projects.map((project) => (
                <option key={project.id} value={project.key}>
                    {project.name}
                </option>
            ))}
            <option value="none">No project</option>
            {/* Keeps an unknown key from the URL on show, rather than a misleading "All projects". */}
            {!known && (
                <option value={filter.project ?? ''} hidden>
                    {filter.project}
                </option>
            )}
        </Select>
    );
}

/** Why a filtered list is empty, and the way back to every flag. */
function NoMatches({ projects, filter }: { projects: Project[]; filter: FlagFilter }) {
    const { can } = usePage().props.auth;
    const project = projects.find((p) => p.key === filter.project);
    const all = (
        <Button outline href="/flags">
            Show all flags
        </Button>
    );

    if (filter.search !== null) {
        return (
            <EmptyState
                className="mt-6"
                icon={SearchIcon}
                title="No flags match"
                description="Try another key or project."
                action={all}
            />
        );
    }

    if (filter.status === 'draft') {
        return (
            <EmptyState
                className="mt-6"
                icon={PencilSquareIcon}
                title="No open drafts"
                description="Changing a flag opens a draft. It's listed here until it's published or discarded."
                action={all}
            />
        );
    }

    if (filter.project === 'none') {
        return (
            <EmptyState
                className="mt-6"
                icon={FolderIcon}
                title="No flags outside a project"
                description="Every flag is in a project."
                action={all}
            />
        );
    }

    return project ? (
        <EmptyState
            className="mt-6"
            icon={FolderIcon}
            title={`No flags in ${project.name} yet`}
            description="Choose this project when you create or edit a flag."
            action={can.manage_flags ? <Button href="/flags/create">Create flag</Button> : all}
        />
    ) : (
        <EmptyState
            className="mt-6"
            icon={FolderIcon}
            title={`No project called ${filter.project}`}
            description="Check the link, or pick a project from the list."
            action={all}
        />
    );
}

type IndexProps = {
    flags: PaginatorData<Flag>;
    /** What each tab lists under the current search and project. */
    counts: { all: number; drafts: number };
    projects: Project[];
    filter: FlagFilter;
};

export default function Index({ flags, counts, projects, filter }: IndexProps) {
    const { can } = usePage().props.auth;
    const names = new Map(projects.map((project) => [project.id, project.name]));
    const filtered = filter.project !== null || filter.search !== null || filter.status !== null;
    const create = can.manage_flags && (
        <Button href="/flags/create">
            <PlusIcon />
            Create flag
        </Button>
    );

    return (
        <>
            <Head title="Flags" />
            <PageHeader title="Flags" action={create} />
            {flags.total === 0 && !filtered ? (
                <EmptyState
                    className="mt-8"
                    icon={FlagIcon}
                    title="No flags yet"
                    description="Create a flag to turn a feature on or off without a deploy."
                    action={create}
                />
            ) : (
                <>
                    <LinkTabs
                        className="mt-4"
                        label="Flags shown"
                        tabs={[
                            {
                                name: 'All flags',
                                href: flagsHref({ ...filter, status: null }),
                                current: filter.status === null,
                                count: counts.all,
                            },
                            {
                                name: 'Drafts',
                                href: flagsHref({ ...filter, status: 'draft' }),
                                current: filter.status === 'draft',
                                count: counts.drafts,
                            },
                        ]}
                    />
                    <div className="mt-6 flex flex-wrap gap-4">
                        <div className="w-full sm:w-72">
                            <Search filter={filter} />
                        </div>
                        {(projects.length > 0 || filter.project !== null) && (
                            <div className="w-full sm:w-48">
                                <ProjectFilter projects={projects} filter={filter} />
                            </div>
                        )}
                    </div>
                    {flags.total === 0 ? (
                        <NoMatches projects={projects} filter={filter} />
                    ) : (
                        <>
                            <TableCard className="mt-6">
                                <TableHead>
                                    <TableRow>
                                        <TableHeader>Key</TableHeader>
                                        {projects.length > 0 && <TableHeader>Project</TableHeader>}
                                        <TableHeader>Active rules</TableHeader>
                                        <TableHeader>Type</TableHeader>
                                        <TableHeader>Default</TableHeader>
                                        <TableHeader>Last updated</TableHeader>
                                    </TableRow>
                                </TableHead>
                                <TableBody>
                                    {flags.data.map((flag) => (
                                        <TableRow key={flag.id} href={`/flags/${flag.key}`} title={flag.key}>
                                            <TableCell className="font-mono font-medium">{flag.key}</TableCell>
                                            {projects.length > 0 && (
                                                <TableCell className="text-zinc-500 dark:text-zinc-400">
                                                    {(flag.project_id !== null && names.get(flag.project_id)) || '—'}
                                                </TableCell>
                                            )}
                                            <TableCell className="tabular-nums">{activeRules(flag)}</TableCell>
                                            <TableCell>
                                                <FlagTypeBadge type={flag.value_type} />
                                            </TableCell>
                                            <TableCell className="max-w-xs truncate font-mono text-zinc-500 dark:text-zinc-400">
                                                {/* A JSON value is too long to read here; the flag's page has it. */}
                                                {flag.value_type !== 'json' && JSON.stringify(flag.default_value)}
                                            </TableCell>
                                            <TableCell className="text-zinc-500 dark:text-zinc-400">
                                                {date.format(new Date(flag.updated_at))}
                                            </TableCell>
                                        </TableRow>
                                    ))}
                                </TableBody>
                            </TableCard>
                            <Paginator paginator={flags} className="mt-6" />
                        </>
                    )}
                </>
            )}
        </>
    );
}

Index.layout = AppLayout;
