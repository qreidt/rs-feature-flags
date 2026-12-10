import { Badge } from '@/components/catalyst/badge';
import type { Flag, FlagRevision } from '@/types';

type Revision = Pick<FlagRevision, 'id' | 'status'>;

/** Live for the flag's published revision, else its status: an older published revision is Published. */
export function RevisionStatusBadge({ flag, revision }: { flag: Flag; revision: Revision }) {
    if (revision.id === flag.published_revision_id) {
        return <Badge color="green">Live</Badge>;
    }
    if (revision.status === 'draft') {
        return <Badge color="amber">Draft</Badge>;
    }

    return <Badge color="zinc">{revision.status === 'published' ? 'Published' : 'Discarded'}</Badge>;
}
