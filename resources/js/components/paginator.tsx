import {
    Pagination,
    PaginationGap,
    PaginationList,
    PaginationNext,
    PaginationPage,
    PaginationPrevious,
} from '@/components/catalyst/pagination';
import { pageHref } from '@/lib/paginator';
import type { Paginator as PaginatorData } from '@/types';

export function Paginator({ paginator, className }: { paginator: PaginatorData<unknown>; className?: string }) {
    const { last_page, links, prev_page_url, next_page_url } = paginator;

    if (last_page <= 1) {
        return null;
    }

    return (
        <Pagination className={className}>
            <PaginationPrevious href={prev_page_url && pageHref(prev_page_url)} />
            <PaginationList>
                {links.slice(1, -1).map((link, index) =>
                    link.url === null ? (
                        <PaginationGap key={`gap-${index}`} />
                    ) : (
                        <PaginationPage key={link.url} href={pageHref(link.url)} current={link.active}>
                            {link.label}
                        </PaginationPage>
                    ),
                )}
            </PaginationList>
            <PaginationNext href={next_page_url && pageHref(next_page_url)} />
        </Pagination>
    );
}
