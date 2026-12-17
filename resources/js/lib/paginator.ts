/** The query of one of the server's page URLs, which are absolute and carry the list's filters. */
export function pageHref(url: string): string {
    return new URL(url).search;
}
