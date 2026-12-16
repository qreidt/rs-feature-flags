/** The flag list's filters, as the server read them from the URL. */
export type FlagFilter = {
    /** `none` for the flags in no project, anything else one project's key. */
    project: string | null;
    /** Any part of the key. */
    search: string | null;
    /** `draft` for the flags with an open draft. */
    status: 'draft' | null;
};

/** The list under these filters. An empty one stays out of the URL. */
export function flagsHref({ project, search, status }: FlagFilter): string {
    const query = new URLSearchParams();

    if (project) query.set('project', project);
    if (search?.trim()) query.set('search', search.trim());
    if (status) query.set('status', status);

    return query.size > 0 ? `/flags?${query}` : '/flags';
}
