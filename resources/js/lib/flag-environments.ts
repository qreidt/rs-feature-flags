import type { Flag } from '@/types';

/** The ids of the environments a flag is on in. A missing row means off, like a row with `enabled` false. */
export function enabledEnvironmentIds(flag: Flag): Set<number> {
    return new Set((flag.flag_environments ?? []).filter((row) => row.enabled).map((row) => row.environment_id));
}
