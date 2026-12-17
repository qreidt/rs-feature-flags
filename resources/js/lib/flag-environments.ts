import type { Flag } from '@/types';

/** How many published rules are serving: those in the environments the flag is on in. */
export function activeRules(flag: Flag): number {
    const rows = flag.published_revision?.flag_environments ?? [];

    return rows.filter((row) => row.enabled).reduce((sum, row) => sum + (row.targeting_rules_count ?? 0), 0);
}
