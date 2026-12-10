import { FolderIcon } from '@heroicons/react/16/solid';
import { Badge } from '@/components/catalyst/badge';
import type { Project } from '@/types';

/** The project a connection or key is limited to. */
export function ProjectBadge({ project }: { project: Project }) {
    return (
        <Badge color="sky">
            <FolderIcon className="size-3" />
            {project.name}
        </Badge>
    );
}
