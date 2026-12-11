import { FolderIcon } from '@heroicons/react/24/outline';
import { Head, Link, usePage } from '@inertiajs/react';
import { Button } from '@/components/catalyst/button';
import { Heading } from '@/components/catalyst/heading';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/catalyst/table';
import { EmptyState } from '@/components/empty-state';
import AppLayout from '@/layouts/app-layout';
import type { Project } from '@/types';

function flagCount(count: number) {
    return count === 1 ? '1 flag' : `${count} flags`;
}

export default function Index({ projects }: { projects: Project[] }) {
    const { can } = usePage().props.auth;

    return (
        <>
            <Head title="Projects" />
            <div className="flex flex-wrap items-end justify-between gap-4">
                <Heading>Projects</Heading>
                {can.manage_projects && <Button href="/projects/create">Create project</Button>}
            </div>
            {projects.length === 0 ? (
                <EmptyState
                    className="mt-8"
                    icon={FolderIcon}
                    title="No projects yet"
                    description="Create a project, like checkout or onboarding, to group the flags that belong together."
                    action={can.manage_projects && <Button href="/projects/create">Create project</Button>}
                />
            ) : (
                <Table className="mt-8">
                    <TableHead>
                        <TableRow>
                            <TableHeader>Name</TableHeader>
                            <TableHeader>Key</TableHeader>
                            <TableHeader>Description</TableHeader>
                            <TableHeader>Flags</TableHeader>
                        </TableRow>
                    </TableHead>
                    <TableBody>
                        {projects.map((project) => (
                            <TableRow
                                key={project.id}
                                href={can.manage_projects ? `/projects/${project.key}/edit` : undefined}
                                title={project.name}
                            >
                                <TableCell className="font-medium">{project.name}</TableCell>
                                <TableCell className="font-mono">{project.key}</TableCell>
                                <TableCell className="max-w-md truncate text-zinc-500 dark:text-zinc-400">
                                    {project.description ?? '—'}
                                </TableCell>
                                <TableCell>
                                    {/* relative lifts the link above the row's edit link, which covers every cell */}
                                    <Link
                                        href={`/flags?project=${project.key}`}
                                        className="relative underline decoration-zinc-950/25 underline-offset-4 hover:decoration-zinc-950 dark:decoration-white/25 dark:hover:decoration-white"
                                    >
                                        {flagCount(project.flags_count ?? 0)}
                                    </Link>
                                </TableCell>
                            </TableRow>
                        ))}
                    </TableBody>
                </Table>
            )}
        </>
    );
}

Index.layout = AppLayout;
