import { describe, expect, it } from 'vite-plus/test';

import type { AuditEvent } from '@/types';

import { describeEvent, type EventPart } from './audit-events';

const event = (action: string, subject_label: string, details: Record<string, unknown> = {}): AuditEvent => ({
    id: 1,
    user_id: 2,
    user_name: 'Ana Souza',
    action,
    subject_type: action.split('.')[0],
    subject_id: 3,
    subject_label,
    details,
    created_at: '2026-12-10T10:12:00Z',
});

// Backticks mark code parts, and brackets the subject, so each row shows both.
const written = (parts: EventPart[]) =>
    parts
        .map(({ text, code, subject }) => {
            const shown = code ? `\`${text}\`` : text;

            return subject ? `[${shown}]` : shown;
        })
        .join('');

describe('describeEvent', () => {
    it.each<[string, string, Record<string, unknown>, string]>([
        ['flag.created', 'checkout-redesign', {}, 'Ana Souza created flag [`checkout-redesign`]'],
        ['flag.updated', 'checkout-redesign', {}, 'Ana Souza edited flag [`checkout-redesign`]'],
        ['flag.deleted', 'old-banner', {}, 'Ana Souza deleted flag [`old-banner`]'],
        ['revision.opened', 'checkout-redesign', { number: 5 }, 'Ana Souza opened a draft of [`checkout-redesign`]'],
        [
            'revision.discarded',
            'checkout-redesign',
            { number: 3 },
            'Ana Souza discarded revision 3 of [`checkout-redesign`]',
        ],
        [
            'revision.published',
            'checkout-redesign',
            { number: 4, comment: 'Widen to 10%' },
            'Ana Souza published revision 4 of [`checkout-redesign`]: Widen to 10%',
        ],
        [
            'revision.published',
            'checkout-redesign',
            { number: 4, comment: null },
            'Ana Souza published revision 4 of [`checkout-redesign`]',
        ],
        [
            'revision.restored',
            'checkout-redesign',
            { number: 6, restored: 2 },
            'Ana Souza restored revision 2 of [`checkout-redesign`] as draft 6',
        ],
        ['environment.created', 'qa', {}, 'Ana Souza created environment [`qa`]'],
        ['environment.updated', 'qa', {}, 'Ana Souza edited environment [`qa`]'],
        ['environment.deleted', 'qa', {}, 'Ana Souza deleted environment [`qa`]'],
        ['sdk_connection.created', 'Checkout web', {}, 'Ana Souza created SDK connection [Checkout web]'],
        ['sdk_connection.updated', 'Checkout web', {}, 'Ana Souza edited SDK connection [Checkout web]'],
        ['sdk_connection.deleted', 'Checkout web', {}, 'Ana Souza deleted SDK connection [Checkout web]'],
        ['project.created', 'checkout', {}, 'Ana Souza created project [`checkout`]'],
        ['project.updated', 'checkout', {}, 'Ana Souza edited project [`checkout`]'],
        ['project.deleted', 'checkout', {}, 'Ana Souza deleted project [`checkout`]'],
        ['saved_group.created', 'beta-testers', { kind: 'ids' }, 'Ana Souza created saved group [`beta-testers`]'],
        ['saved_group.updated', 'beta-testers', {}, 'Ana Souza edited saved group [`beta-testers`]'],
        ['saved_group.deleted', 'old-testers', {}, 'Ana Souza deleted saved group [`old-testers`]'],
        ['attribute.created', 'plan', { data_type: 'enum' }, 'Ana Souza created attribute [`plan`]'],
        ['attribute.updated', 'plan', {}, 'Ana Souza edited attribute [`plan`]'],
        ['attribute.archived', 'plan_tier', {}, 'Ana Souza archived attribute [`plan_tier`]'],
        ['attribute.unarchived', 'plan_tier', {}, 'Ana Souza unarchived attribute [`plan_tier`]'],
        ['attribute.deleted', 'plan_tier', {}, 'Ana Souza deleted attribute [`plan_tier`]'],
        ['api_key.created', 'Checkout service', {}, 'Ana Souza created API key [Checkout service]'],
        ['api_key.deleted', 'Checkout service', {}, 'Ana Souza deleted API key [Checkout service]'],
        ['webhook.created', 'Deploy bot', {}, 'Ana Souza created webhook [Deploy bot]'],
        ['webhook.updated', 'Deploy bot', {}, 'Ana Souza edited webhook [Deploy bot]'],
        ['webhook.deleted', 'Deploy bot', {}, 'Ana Souza deleted webhook [Deploy bot]'],
        ['webhook.secret_rotated', 'Deploy bot', {}, 'Ana Souza rotated the secret of webhook [Deploy bot]'],
        [
            'user.role_changed',
            'Bruno Lima',
            { role: { from: 'viewer', to: 'editor' } },
            "Ana Souza changed [Bruno Lima]'s role from viewer to editor",
        ],
        ['user.removed', 'Bruno Lima', {}, 'Ana Souza removed [Bruno Lima]'],
        [
            'invitation.created',
            'lia@example.com',
            { role: 'editor' },
            'Ana Souza invited [lia@example.com] as an editor',
        ],
        [
            'invitation.created',
            'rui@example.com',
            { role: 'viewer' },
            'Ana Souza invited [rui@example.com] as a viewer',
        ],
        ['invitation.revoked', 'rui@example.com', {}, 'Ana Souza revoked the invitation for [rui@example.com]'],
        [
            'invitation.accepted',
            'lia@example.com',
            { role: 'editor' },
            'Ana Souza accepted the invitation for [lia@example.com]',
        ],
        ['experiment.created', 'Pricing test', {}, 'Ana Souza did experiment.created to [Pricing test]'],
    ])('%s reads %#', (action, label, details, sentence) => {
        expect(written(describeEvent(event(action, label, details)))).toBe(sentence);
    });

    it.each<[string, Record<string, unknown>, string]>([
        ['flag.created', {}, 'Ana Souza created the flag'],
        ['flag.updated', {}, 'Ana Souza edited the flag'],
        ['revision.opened', { number: 5 }, 'Ana Souza opened a draft'],
        ['revision.discarded', { number: 3 }, 'Ana Souza discarded revision 3'],
        ['revision.published', { number: 4, comment: 'Widen to 10%' }, 'Ana Souza published revision 4: Widen to 10%'],
        ['revision.restored', { number: 6, restored: 2 }, 'Ana Souza restored revision 2 as draft 6'],
    ])('on the flag page, %s reads %#', (action, details, sentence) => {
        expect(written(describeEvent(event(action, 'checkout-redesign', details), { subject: false }))).toBe(sentence);
    });
});
