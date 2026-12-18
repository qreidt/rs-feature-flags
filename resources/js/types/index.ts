/** Viewers read, editors change flags, admins also run environments, keys and users. */
export type Role = 'viewer' | 'editor' | 'admin';

export type User = {
    id: number;
    name: string;
    email: string;
    role: Role;
};

/** What the signed-in user may change, from the server's policies. All false for a guest. */
export type Can = {
    manage_flags: boolean;
    manage_environments: boolean;
    manage_sdk_connections: boolean;
    manage_api_keys: boolean;
    manage_users: boolean;
    manage_projects: boolean;
    manage_saved_groups: boolean;
    manage_attributes: boolean;
    manage_webhooks: boolean;
};

export type ValueType = 'boolean' | 'string' | 'number' | 'json';

export type Flag = {
    id: number;
    key: string;
    value_type: ValueType;
    description: string | null;
    /** A copy of the live revision's. */
    default_value: unknown;
    project_id: number | null;
    /** The live revision. */
    published_revision_id: number | null;
    created_at: string;
    updated_at: string;
    /** Only when the server loaded it, with its rows for the list. */
    published_revision?: FlagRevision | null;
};

/** What every tab of a flag's page says above its own content. */
export type FlagHeader = {
    project: Project | null;
    /** The live revision's number. */
    live: number;
    draft: OpenDraft | null;
    /** Whether the tab shows the live revision though a draft is open. */
    viewing_live: boolean;
};

export type OpenDraft = {
    number: number;
    /** How many changes it holds over the live revision. */
    changes: number;
};

/** Only the flag's pointer says which published revision is live. */
export type RevisionStatus = 'draft' | 'published' | 'discarded';

/** One numbered version of a flag's default value, switches and rules. */
export type FlagRevision = {
    id: number;
    flag_id: number;
    number: number;
    status: RevisionStatus;
    default_value: unknown;
    comment: string | null;
    created_by: number | null;
    published_by: number | null;
    published_at: string | null;
    created_at: string;
    updated_at: string;
    flag_environments?: FlagEnvironment[];
    /** Only when the server loaded it: null once that user is removed. */
    creator?: User | null;
};

/** A rule's share of the users it matches, bucketed by one attribute. */
export type Rollout = {
    percentage: number;
    hash_attribute: string;
};

/** A rule as two revisions are compared: the parts that decide what it serves. */
export type RuleState = {
    origin_id: number;
    description: string | null;
    conditions: Condition[];
    value: unknown;
    rollout: Rollout | null;
};

/**
 * One difference between two revisions. A rule's `number` is its place from 1, as the flag page
 * lists it: in the newer revision, or the older one for a removed rule.
 */
export type Change =
    | { kind: 'default_value'; from: unknown; to: unknown }
    | { kind: 'switch'; environment_id: number; from: boolean; to: boolean }
    | { kind: 'rule_added'; environment_id: number; number: number; rule: RuleState }
    | { kind: 'rule_removed'; environment_id: number; number: number; rule: RuleState }
    | { kind: 'rule_edited'; environment_id: number; number: number; from: RuleState; to: RuleState }
    | {
          kind: 'rollout';
          environment_id: number;
          number: number;
          rule: RuleState;
          from: Rollout | null;
          to: Rollout | null;
      }
    | { kind: 'rule_moved'; environment_id: number; from: number; to: number; rule: RuleState };

export type Environment = {
    id: number;
    key: string;
    description: string | null;
    /** Only admins change a flag's switch, rules, order or rollouts here. */
    protected: boolean;
    created_at: string;
    updated_at: string;
};

/** A group of related flags. A flag is in at most one. */
export type Project = {
    id: number;
    key: string;
    name: string;
    description: string | null;
    created_at: string;
    updated_at: string;
    /** Only when the server counted them. */
    flags_count?: number;
    sdk_connections_count?: number;
    api_keys_count?: number;
};

export type GroupKind = 'ids' | 'conditions';

/**
 * A reusable set of users that rules point at by key: a list of IDs held in one attribute, or
 * conditions that must all match.
 */
export type SavedGroup = {
    id: number;
    key: string;
    name: string;
    description: string | null;
    kind: GroupKind;
    /** The attribute an ID list holds. `id` for a condition group, which doesn't use it. */
    attribute: string;
    ids: string[];
    conditions: Condition[];
    created_at: string;
    updated_at: string;
};

/** A group as lists show it, with sizes in place of its members. */
export type GroupSummary = Omit<SavedGroup, 'ids' | 'conditions' | 'created_at' | 'updated_at'> & {
    id_count: number;
    condition_count: number;
};

/** A flag and environment with a rule naming a group, in its live revision, its open draft or both. */
export type GroupUse = {
    flag: string;
    environment: string;
    live: boolean;
    draft: boolean;
};

export type DataType = 'string' | 'number' | 'boolean' | 'enum';

/**
 * An attribute apps send, declared with a type so the admin offers only the operators and values
 * that fit it. Evaluation never reads the schema.
 */
export type Attribute = {
    id: number;
    /** Exactly as apps send it, dots included. */
    key: string;
    data_type: DataType;
    /** In order. Enums only. */
    enum_values: string[];
    description: string | null;
    /** It names a user or account, so it can split rollouts and back ID groups. */
    identifier: boolean;
    /** Left out of the rule form. Rules already using it keep working. */
    archived: boolean;
    created_at: string;
    updated_at: string;
};

/** How many live or draft rules and saved groups name an attribute. */
export type AttributeUse = { rules: number; groups: number };

/** An attribute as the list shows it, with its uses. */
export type AttributeRow = Attribute & AttributeUse;

/** One app reading one environment's flags. The client key is public: it ships in the app's code. */
export type SdkConnection = {
    id: number;
    name: string;
    environment_id: number;
    /** `null` reads every flag. */
    project_id: number | null;
    client_key: string;
    created_at: string;
    updated_at: string;
    environment?: Environment;
    project?: Project | null;
};

/**
 * A backend's secret key for one environment. Only the prefix is listed: the server keeps a hash of
 * the secret, never the secret itself.
 */
export type WebhookEvent = 'flags.published' | 'saved_group.updated';

export type Webhook = {
    id: number;
    name: string;
    url: string;
    /** `null` hears every environment. */
    environment_id: number | null;
    events: WebhookEvent[];
    enabled: boolean;
    created_at: string;
    updated_at: string;
    environment?: Environment | null;
};

/** One attempt to deliver an event to a webhook. */
export type WebhookDelivery = {
    id: number;
    webhook_id: number;
    /** Such as `flags.published` or `ping`. */
    event: string;
    /** The `webhook-id` header, the same on every attempt. */
    event_id: string;
    attempt: number;
    /** `null` when no response arrived; `error` says why. */
    status_code: number | null;
    error: string | null;
    duration_ms: number;
    created_at: string;
};

export type ApiKey = {
    id: number;
    name: string;
    environment_id: number;
    /** `null` evaluates every flag. */
    project_id: number | null;
    prefix: string;
    created_at: string;
    updated_at: string;
    environment?: Environment;
    project?: Project | null;
};

/** Someone asked to create an account with a role. The link's token never comes back. */
export type Invitation = {
    id: number;
    email: string;
    role: Role;
    invited_by: number | null;
    expires_at: string;
    accepted_at: string | null;
    created_at: string;
    updated_at: string;
    /** Null once the admin who sent it is removed. */
    inviter?: User | null;
};

/** Flashed to the users page once, right after an invitation is saved. */
export type IssuedInvitation = {
    email: string;
    link: string;
    expires_at: string;
};

/** Flashed to the key list once, right after a key is issued. */
export type IssuedKey = {
    name: string;
    secret: string;
};

/** A flag's state in one environment, in one revision. No row means off. */
export type FlagEnvironment = {
    id: number;
    flag_id: number;
    flag_revision_id: number;
    environment_id: number;
    enabled: boolean;
    created_at: string;
    updated_at: string;
    targeting_rules?: TargetingRule[];
    /** Only on the flag list, which loads no rules. */
    targeting_rules_count?: number;
};

export type Operator =
    | 'equals'
    | 'not_equals'
    | 'in'
    | 'not_in'
    | 'contains'
    | 'greater_than'
    | 'greater_than_or_equal'
    | 'less_than'
    | 'less_than_or_equal'
    | 'in_group'
    | 'not_in_group'
    | 'matches_group'
    | 'not_matches_group';

export type Condition = {
    attribute: string;
    operator: Operator;
    values: string[];
};

/** One rule of a flag in one environment. The first whose conditions all match serves its value. */
export type TargetingRule = {
    id: number;
    flag_environment_id: number;
    /** The rule's identity across revisions, and the id apps and evaluations report. */
    origin_id: number;
    position: number;
    description: string | null;
    conditions: Condition[];
    /** From 0 to 100. `null` serves every user who matches the conditions. */
    rollout_percentage: number | null;
    /** The attribute whose value picks a user's bucket. Only read when there's a percentage. */
    hash_attribute: string;
    value: unknown;
    created_at: string;
    updated_at: string;
};

/** Why an environment serves what it does, as `evaluate` decides. */
export type Reason = 'off' | 'rule' | 'default';

/** One environment's result from testing attributes on the flag page. */
export type Evaluation = {
    environment_id: number;
    value: unknown;
    reason: Reason;
    rule_id?: number;
};

/** One change someone made in the admin, as `audit::record` wrote it. */
export type AuditEvent = {
    id: number;
    /** Null once the user is removed: `user_name` keeps their name. */
    user_id: number | null;
    user_name: string;
    /** Such as `flag.created` or `revision.published`. */
    action: string;
    subject_type: string;
    subject_id: number;
    /** The subject's key or name at the time. */
    subject_label: string;
    details: Record<string, unknown>;
    created_at: string;
};

/** What a flag serves in one environment, by its live revision. */
export type FlagState =
    | { kind: 'off' }
    /** `percent` is from the first rule by position that serves part of the users it matches. */
    | { kind: 'rollout'; percent: number; count: number }
    | { kind: 'rules'; count: number }
    /** On with no rules, so everyone gets the default value. */
    | { kind: 'default' };

/** What the dashboard compares across environments: the switch and the rollout, not the rules. */
export type Reach = { kind: 'off' } | { kind: 'on' } | { kind: 'percent'; percent: number };

/** Other environments that read one way, where the shown one reads another. */
export type Elsewhere = {
    reach: Reach;
    environments: string[];
};

/** One flag in the dashboard's table, in the environment shown. */
export type DashboardFlag = {
    key: string;
    value_type: ValueType;
    project: Project | null;
    draft_open: boolean;
    state: FlagState;
    /** Empty when the flag reads the same everywhere. */
    elsewhere: Elsewhere[];
    updated_at: string;
};

/** One environment's card on the dashboard. */
export type EnvironmentSummary = {
    key: string;
    description: string | null;
    protected: boolean;
    /** The flags not off here. */
    flags_on: number;
    /** The flags in a partial rollout here. */
    partial: number;
    /** The requests its SDK connections and API keys made in the last 24 hours. */
    requests_24h: number;
    health: EnvironmentHealth;
};

/**
 * The chip on an environment's card, the first that holds: a webhook that hears it is failing
 * (admins only), nothing reads it, its readers made no request in 24 hours, or all is well.
 */
export type EnvironmentHealth = 'failing' | 'no_readers' | 'quiet' | 'healthy';

/** One hour of an environment's requests. */
export type HourlyPoint = {
    /** The hour's start, in UTC. */
    hour: string;
    requests: number;
    /** Of those, the ones answered 304. */
    unchanged: number;
};

/** What a webhook's latest delivery says about it. */
export type WebhookStatus =
    | { kind: 'healthy' }
    | { kind: 'failing'; next_retry_at: string }
    | { kind: 'gave_up'; attempts: number }
    | { kind: 'disabled' }
    | { kind: 'no_deliveries' };

/** A webhook that hears the dashboard's environment, for admins. */
export type DashboardWebhook = {
    id: number;
    name: string;
    /** Null hears every environment. */
    environment_id: number | null;
    status: WebhookStatus;
    /** The events sent in the last 24 hours. */
    sent: number;
    /** Of those, the events whose latest attempt succeeded. */
    delivered: number;
};

/** An open draft as the dashboard's tile names it. */
export type DraftSummary = {
    flag: string;
    /** Null once the user who opened it is removed. */
    by: string | null;
    opened_at: string;
};

/** The numbers above the dashboard's flags, for the environment shown. */
export type DashboardTiles = {
    /** The open drafts that would change the environment, the newest two named. */
    drafts: { count: number; first: DraftSummary[] };
    /** Across every server process. */
    streams_open: number;
};

/** An app or backend that reads an environment's flags, on the dashboard. */
export type Reader = {
    kind: 'sdk_connection' | 'api_key';
    id: number;
    name: string;
    /** An API key's prefix, null for a connection. */
    prefix: string | null;
    /** The project it's limited to, if any. */
    project: Project | null;
    requests_24h: number;
    /** Its newest request, null before the first. */
    last_used_at: string | null;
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
    prev_page_url: string | null;
    next_page_url: string | null;
    links: PaginatorLink[];
};

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        flashDataType: {
            evaluations?: Evaluation[];
            /** The number of the revision just published. */
            published?: number;
            issued_key?: IssuedKey;
            issued_invitation?: IssuedInvitation;
            /** Set when a webhook's signing secret was just replaced. */
            secret_rotated?: boolean;
            /** The event id of the test just queued by Send test. */
            ping?: string;
        };
        sharedPageProps: {
            name: string;
            status: string | null;
            auth: { user: User | null; can: Can };
        };
    }
}
