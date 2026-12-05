import { describe, expect, it } from 'vite-plus/test';

import type { Operator } from '@/types';

import { describeCondition, type SentencePart, valuesFromText, valuesText } from './targeting-rules';

// Backticks mark code parts, as the ticket writes the sentences.
const written = (parts: SentencePart[]) => parts.map(({ text, code }) => (code ? `\`${text}\`` : text)).join('');

describe('describeCondition', () => {
    it.each<[Operator, string, string[], string]>([
        ['equals', 'country', ['BR'], '`country` is `BR`'],
        ['not_equals', 'plan', ['free'], '`plan` is not `free`'],
        ['in', 'country', ['BR', 'PT'], '`country` is one of `BR`, `PT`'],
        ['not_in', 'country', ['US', 'CA', 'MX'], '`country` is none of `US`, `CA`, `MX`'],
        ['contains', 'email', ['@acme.com'], '`email` contains `@acme.com`'],
        ['greater_than', 'age', ['17'], '`age` is greater than `17`'],
        ['greater_than_or_equal', 'seats', ['10'], '`seats` is at least `10`'],
        ['less_than', 'build', ['420'], '`build` is less than `420`'],
        ['less_than_or_equal', 'score', ['2.5'], '`score` is at most `2.5`'],
    ])('%s reads %#', (operator, attribute, values, sentence) => {
        expect(written(describeCondition({ attribute, operator, values }))).toBe(sentence);
    });
});

describe('valuesFromText', () => {
    it.each<[Operator, string, string[]]>([
        ['in', 'BR\nPT\nAO', ['BR', 'PT', 'AO']],
        ['in', ' BR \n\n  PT\r\n', ['BR', 'PT']],
        ['not_in', 'US', ['US']],
        ['in', '\n \n', []],
        ['equals', ' pro ', ['pro']],
        ['equals', '', []],
        ['greater_than', '2.5', ['2.5']],
    ])('%s from %j gives %j', (operator, text, values) => {
        expect(valuesFromText(operator, text)).toEqual(values);
    });
});

describe('valuesText', () => {
    it.each<[Operator, string[], string]>([
        ['in', ['BR', 'PT'], 'BR\nPT'],
        ['not_in', [], ''],
        ['equals', ['pro'], 'pro'],
        ['contains', [], ''],
    ])('%s of %j shows %j', (operator, values, text) => {
        expect(valuesText(operator, values)).toBe(text);
    });
});
