import { FlagIcon, FolderIcon } from '@heroicons/react/24/outline';
import { Head, router, usePage } from '@inertiajs/react';
import { Badge } from '@/components/catalyst/badge';
import { Button } from '@/components/catalyst/button';
import { Heading } from '@/components/catalyst/heading';
import { Select } from '@/components/catalyst/select';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/catalyst/table';
import { EmptyState } from '@/components/empty-state';
import { FlagTypeBadge } from '@/components/flag-type-badge';
import { Paginator } from '@/components/paginator';
import AppLayout from '@/layouts/app-layout';
import { enabledEnvironmentIds } from '@/lib/flag-environments';
import type { Environment, Flag, Paginator as PaginatorData, Project } from '@/types';

const date = new Intl.DateTimeFormat('en', { dateStyle: 'medium' });

function EnvironmentBadges({ flag, environments }: { flag: Flag; environments: Environment[] }) {
    const on = enabledEnvironmentIds(flag);

    return (
        <div className="flex flex-wrap gap-1">
            {environments.map((environment) => {
                const enabled = on.has(environment.id);

                return (
                    <Badge key={environment.id} color={enabled ? 'green' : 'zinc'} className="font-mono">
                        {environment.key}
                        <span className="sr-only">{enabled ? ' on' : ' off'}</span>
                    </Badge>
                );
            })}
        </div>
    );
}

/** `null` lists every flag, `none` the flags in no project, and anything else one project's key. */
type Filter = { project: string | null };

function ProjectFilter({ projects, filter }: { projects: Project[]; filter: Filter }) {
    const known =
        filter.project === null || filter.project === 'none' || projects.some((p) => p.key === filter.project);

    return (
        <Select
            aria-label="Project"
            value={filter.project ?? ''}
            onChange={(event) => router.get('/flags', event.target.value ? { project: event.target.value } : {})}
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

function NoFlags({ projects, filter }: { projects: Project[]; filter: Filter }) {
    const { can } = usePage().props.auth;
    const create = can.manage_flags && <Button href="/flags/create">Create flag</Button>;

    if (filter.project === null) {
        return (
            <EmptyState
                className="mt-8"
                icon={FlagIcon}
                title="No flags yet"
                description="Create a flag to turn a feature on or off without a deploy."
                action={create}
            />
        );
    }

    const all = (
        <Button outline href="/flags">
            Show all flags
        </Button>
    );

    if (filter.project === 'none') {
        return (
            <EmptyState
                className="mt-8"
                icon={FolderIcon}
                title="No flags outside a project"
                description="Every flag is in a project."
                action={all}
            />
        );
    }

    const project = projects.find((p) => p.key === filter.project);

    return project ? (
        <EmptyState
            className="mt-8"
            icon={FolderIcon}
            title={`No flags in ${project.name} yet`}
            description="Choose this project when you create or edit a flag."
            action={create || all}
        />
    ) : (
        <EmptyState
            className="mt-8"
            icon={FolderIcon}
            title={`No project called ${filter.project}`}
            description="Check the link, or pick a project from the list."
            action={all}
        />
    );
}

type IndexProps = {
    flags: PaginatorData<Flag>;
    environments: Environment[];
    projects: Project[];
    filter: Filter;
};

export default function Index({ flags, environments, projects, filter }: IndexProps) {
    const { can } = usePage().props.auth;
    const names = new Map(projects.map((project) => [project.id, project.name]));

    return (
        <>
            <Head title="Flags" />
            <div className="flex flex-wrap items-end justify-between gap-4">
                <Heading>Flags</Heading>
                <div className="flex w-full flex-wrap items-center gap-4 sm:w-auto">
                    {(projects.length > 0 || filter.project !== null) && (
                        <div className="min-w-0 flex-1 sm:w-48 sm:flex-none">
                            <ProjectFilter projects={projects} filter={filter} />
                        </div>
                    )}
                    {can.manage_flags && <Button href="/flags/create">Create flag</Button>}
                </div>
            </div>
            {flags.total === 0 ? (
                <NoFlags projects={projects} filter={filter} />
            ) : (
                <>
                    <Table className="mt-8">
                        <TableHead>
                            <TableRow>
                                <TableHeader>Key</TableHeader>
                                <TableHeader>Type</TableHeader>
                                {projects.length > 0 && <TableHeader>Project</TableHeader>}
                                {environments.length > 0 && <TableHeader>Environments</TableHeader>}
                                <TableHeader>Default value</TableHeader>
                                <TableHeader>Updated</TableHeader>
                            </TableRow>
                        </TableHead>
                        <TableBody>
                            {flags.data.map((flag) => (
                                <TableRow key={flag.id} href={`/flags/${flag.key}`} title={flag.key}>
                                    <TableCell className="font-mono font-medium">{flag.key}</TableCell>
                                    <TableCell>
                                        <FlagTypeBadge type={flag.value_type} />
                                    </TableCell>
                                    {projects.length > 0 && (
                                        <TableCell className="text-zinc-500 dark:text-zinc-400">
                                            {(flag.project_id !== null && names.get(flag.project_id)) || '—'}
                                        </TableCell>
                                    )}
                                    {environments.length > 0 && (
                                        <TableCell>
                                            <EnvironmentBadges flag={flag} environments={environments} />
                                        </TableCell>
                                    )}
                                    <TableCell className="max-w-xs truncate font-mono text-zinc-500 dark:text-zinc-400">
                                        {JSON.stringify(flag.default_value)}
                                    </TableCell>
                                    <TableCell className="text-zinc-500 dark:text-zinc-400">
                                        {date.format(new Date(flag.updated_at))}
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                    <Paginator paginator={flags} className="mt-6" />
                </>
            )}
        </>
    );
}

Index.layout = AppLayout;
