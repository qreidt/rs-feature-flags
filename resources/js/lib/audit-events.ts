import type { AuditEvent } from '@/types';

/** A piece of an event's sentence. The subject part is where a page links the subject. */
export type EventPart = { text: string; code?: boolean; subject?: boolean };

/** The subject types the log filters by, with their labels. */
export const subjectTypes: [string, string][] = [
    ['flag', 'Flags'],
    ['environment', 'Environments'],
    ['sdk_connection', 'SDK connections'],
    ['project', 'Projects'],
    ['saved_group', 'Saved groups'],
    ['attribute', 'Attributes'],
    ['api_key', 'API keys'],
    ['webhook', 'Webhooks'],
    ['user', 'Users'],
    ['invitation', 'Invitations'],
];

const verbs: Record<string, string> = {
    created: 'created',
    updated: 'edited',
    deleted: 'deleted',
    archived: 'archived',
    unarchived: 'unarchived',
};

/** Keys read as code: flags, environments, projects, saved groups and attributes are named by their key. */
const nouns: Record<string, [string, boolean]> = {
    flag: ['flag', true],
    environment: ['environment', true],
    project: ['project', true],
    saved_group: ['saved group', true],
    attribute: ['attribute', true],
    sdk_connection: ['SDK connection', false],
    api_key: ['API key', false],
    webhook: ['webhook', false],
};

const article = (role: unknown) => (role === 'editor' || role === 'admin' ? 'an' : 'a');

/**
 * An event as a sentence, the actor first: "Ana Souza published revision 4 of `checkout-redesign`:
 * Widen to 10%". With `subject: false`, for the flag's own page, flag and revision sentences leave
 * the flag out.
 */
export function describeEvent(event: AuditEvent, { subject = true }: { subject?: boolean } = {}): EventPart[] {
    const { details } = event;
    const text = (value: unknown) => (typeof value === 'string' || typeof value === 'number' ? String(value) : '');
    const [number, restored, comment, role] = [details.number, details.restored, details.comment, details.role].map(
        text,
    );
    const [type, verb] = event.action.split('.');
    const actor: EventPart = { text: event.user_name };
    const named = (code: boolean): EventPart => ({ text: event.subject_label, code, subject: true });
    const flag = named(true);
    const ofFlag = (before: string, after = ''): EventPart[] =>
        subject
            ? [actor, { text: `${before} of ` }, flag, ...(after ? [{ text: after }] : [])]
            : [actor, { text: before + after }];

    switch (event.action) {
        case 'flag.created':
        case 'flag.updated':
        case 'flag.deleted':
            return subject
                ? [actor, { text: ` ${verbs[verb]} flag ` }, flag]
                : [actor, { text: ` ${verbs[verb]} the flag` }];
        case 'revision.opened':
            return subject ? [actor, { text: ' opened a draft of ' }, flag] : [actor, { text: ' opened a draft' }];
        case 'revision.discarded':
            return ofFlag(` discarded revision ${number}`);
        case 'revision.published':
            return ofFlag(` published revision ${number}`, comment ? `: ${comment}` : '');
        case 'revision.restored':
            return ofFlag(` restored revision ${restored}`, ` as draft ${number}`);
        case 'user.role_changed': {
            const change = details.role as { from: string; to: string };

            return [
                actor,
                { text: ' changed ' },
                named(false),
                { text: `'s role from ${change.from} to ${change.to}` },
            ];
        }
        case 'user.removed':
            return [actor, { text: ' removed ' }, named(false)];
        case 'invitation.created':
            return [actor, { text: ' invited ' }, named(false), { text: ` as ${article(role)} ${role}` }];
        case 'invitation.revoked':
            return [actor, { text: ' revoked the invitation for ' }, named(false)];
        case 'invitation.accepted':
            return [actor, { text: ' accepted the invitation for ' }, named(false)];
        case 'webhook.secret_rotated':
            return [actor, { text: ' rotated the secret of webhook ' }, named(false)];
    }

    if (type in nouns && verb in verbs) {
        const [noun, code] = nouns[type];

        return [actor, { text: ` ${verbs[verb]} ${noun} ` }, named(code)];
    }

    return [actor, { text: ` did ${event.action} to ` }, named(false)];
}
