export type Crumb = {
    name: string;
    /** Not needed on the last crumb, the page itself. */
    href?: string;
    /** For flag, environment and attribute keys. */
    mono?: boolean;
};

/** The layout props for a page's breadcrumbs, after the sidebar item the page is under. */
export function crumbs(...crumbs: Crumb[]) {
    return { crumbs };
}

export function flagCrumb(flag: { key: string }): Crumb {
    return { name: flag.key, href: `/flags/${flag.key}`, mono: true };
}
