import { Fragment } from 'react';
import { Code, TextLink } from '@/components/catalyst/text';
import { describeCondition, describeRollout, type SentencePart } from '@/lib/targeting-rules';
import type { GroupSummary, RuleState, TargetingRule } from '@/types';

type Sentence = Pick<RuleState, 'conditions' | 'value' | 'rollout'>;

/** A saved rule in the shape the sentence reads, which is how revisions compare it too. */
export function sentenceOf(rule: TargetingRule): Sentence {
    return {
        conditions: rule.conditions,
        value: rule.value,
        rollout:
            rule.rollout_percentage === null
                ? null
                : { percentage: rule.rollout_percentage, hash_attribute: rule.hash_attribute },
    };
}

export function ServedValue({ value }: { value: unknown }) {
    return <Code className="break-all">{JSON.stringify(value)}</Code>;
}

export function Parts({ parts }: { parts: SentencePart[] }) {
    return (
        <>
            {parts.map((part, index) =>
                part.code ? (
                    <Code key={index}>{part.text}</Code>
                ) : part.href ? (
                    <TextLink key={index} href={part.href}>
                        {part.text}
                    </TextLink>
                ) : (
                    <Fragment key={index}>{part.text}</Fragment>
                ),
            )}
        </>
    );
}

/**
 * "If `country` is one of `BR`, `PT`, serve `true` to 25% of users by `id`". `groups` names the
 * groups that conditions point at; without them a group reads as its key.
 */
export function RuleSentence({ conditions, value, rollout, groups }: Sentence & { groups?: GroupSummary[] }) {
    const share = rollout ? <Parts parts={describeRollout(rollout.percentage, rollout.hash_attribute)} /> : null;

    if (conditions.length === 0) {
        return share ? (
            <>
                {share} get <ServedValue value={value} />
            </>
        ) : (
            <>
                Everyone gets <ServedValue value={value} />
            </>
        );
    }

    return (
        <>
            If{' '}
            {conditions.map((condition, index) => (
                <Fragment key={index}>
                    {index > 0 && ' and '}
                    <Parts parts={describeCondition(condition, groups)} />
                </Fragment>
            ))}
            , serve <ServedValue value={value} />
            {share && <> to {share}</>}
        </>
    );
}
