const scheme = /^[a-z][a-z\d+.-]*:/i;

// Paths and queries are resolved too, because browsers read `//host` and `/\host` as another origin.
// Queries count as app URLs since Catalyst's pagination links are `?page=n`.
export function isAppHref(href: string, origin: string): boolean {
    const isPathOrQuery = href.startsWith('/') || href.startsWith('?');

    if (!isPathOrQuery && !scheme.test(href)) {
        return false;
    }

    try {
        return new URL(href, origin).origin === origin;
    } catch {
        return false;
    }
}
