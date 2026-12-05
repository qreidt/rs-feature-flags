export type User = {
    id: number;
    name: string;
    email: string;
};

export type ValueType = 'boolean' | 'string' | 'number' | 'json';

export type Flag = {
    id: number;
    key: string;
    value_type: ValueType;
    description: string | null;
    default_value: unknown;
    created_at: string;
    updated_at: string;
    flag_environments?: FlagEnvironment[];
};

export type Environment = {
    id: number;
    key: string;
    description: string | null;
    created_at: string;
    updated_at: string;
};

/** A flag's state in one environment. No row means off. */
export type FlagEnvironment = {
    id: number;
    flag_id: number;
    environment_id: number;
    enabled: boolean;
    created_at: string;
    updated_at: string;
};

export type PaginatorLink = {
    url: string | null;
    label: string;
    page?: number;
    active: boolean;
};

export type Paginator<T> = {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    links: PaginatorLink[];
};

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: {
            name: string;
            status: string | null;
            auth: { user: User | null };
        };
    }
}
