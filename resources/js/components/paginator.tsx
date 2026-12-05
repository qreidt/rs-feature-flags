import {
    Pagination,
    PaginationGap,
    PaginationList,
    PaginationNext,
    PaginationPage,
    PaginationPrevious,
} from '@/components/catalyst/pagination';
import type { Paginator as PaginatorData } from '@/types';

// The paginator's own URLs are absolute, and the kit's links are for app URLs, so pages link by query.
const href = (page: number) => `?page=${page}`;

export function Paginator({ paginator, className }: { paginator: PaginatorData<unknown>; className?: string }) {
    const { current_page, last_page, links } = paginator;

    if (last_page <= 1) {
        return null;
    }

    return (
        <Pagination className={className}>
            <PaginationPrevious href={current_page > 1 ? href(current_page - 1) : null} />
            <PaginationList>
                {links.slice(1, -1).map((link, index) =>
                    link.page === undefined ? (
                        <PaginationGap key={`gap-${index}`} />
                    ) : (
                        <PaginationPage key={link.page} href={href(link.page)} current={link.active}>
                            {link.page}
                        </PaginationPage>
                    ),
                )}
            </PaginationList>
            <PaginationNext href={current_page < last_page ? href(current_page + 1) : null} />
        </Pagination>
    );
}
