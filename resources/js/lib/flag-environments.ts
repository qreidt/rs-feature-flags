import type { Flag } from '@/types';

/**
 * The ids of the environments a flag is on in, as published. A missing row means off, like a row with
 * `enabled` false.
 */
export function enabledEnvironmentIds(flag: Flag): Set<number> {
    const rows = flag.published_revision?.flag_environments ?? [];

    return new Set(rows.filter((row) => row.enabled).map((row) => row.environment_id));
}
