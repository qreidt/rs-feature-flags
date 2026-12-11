export {
    type Client,
    type ClientEvaluation,
    type ClientOptions,
    createClient,
    type EventSourceConstructor,
    type EventSourceLike,
} from './client.js';
export { bucket, evaluate } from './evaluate.js';
export type {
    Attributes,
    Condition,
    Evaluation,
    FlagDefinition,
    Json,
    Operator,
    Payload,
    Rollout,
    RuleDefinition,
    SavedGroup,
    SavedGroups,
} from './evaluate.js';
