import { Dialog, DialogDescription, DialogTitle } from '@/components/catalyst/dialog';
import { Code } from '@/components/catalyst/text';
import { TargetingRuleForm } from '@/components/targeting-rule-form';
import type { Attribute, Flag, GroupSummary, OpenDraft, TargetingRule } from '@/types';

export type RuleDialogProps = {
    open: boolean;
    onClose: () => void;
    flag: Flag;
    /** The environment's key. */
    environment: string;
    /** The draft its changes go to. With none, saving opens one. */
    draft: OpenDraft | null;
    /** Every saved group. */
    groups: GroupSummary[];
    /** The schema. With some, attributes and the hash attribute are picked from it. */
    attributes: Attribute[];
    /** The rule to edit and its place in the list, from 1. A new rule without it. */
    editing?: { rule: TargetingRule; number: number };
};

/** Adds or edits a rule in the flag's draft. A closed dialog unmounts, so it always starts from the saved rule. */
export function RuleDialog({ open, onClose, flag, environment, draft, groups, attributes, editing }: RuleDialogProps) {
    return (
        <Dialog size="3xl" open={open} onClose={onClose}>
            <DialogTitle>
                {editing ? `Edit rule ${editing.number}` : 'Add rule'} in <Code>{environment}</Code>
            </DialogTitle>
            <DialogDescription>
                {draft ? `Changes go to draft revision ${draft.number}.` : 'Saving opens a new draft.'} Apps keep the
                live revision until the draft is published.
            </DialogDescription>
            <TargetingRuleForm
                flag={flag}
                rulesUrl={`/flags/${flag.key}/environments/${environment}/rules`}
                groups={groups}
                attributes={attributes}
                rule={editing?.rule}
                onClose={onClose}
            />
        </Dialog>
    );
}
