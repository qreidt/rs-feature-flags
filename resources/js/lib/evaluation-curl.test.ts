import { describe, expect, it } from 'vite-plus/test';

import { evaluationCurl } from './evaluation-curl';

describe('evaluationCurl', () => {
    const curl = evaluationCurl('https://flags.example.com', 'sk_Q7fK2vX9aLmN4pR8tY1wE6zB3cH5jD0gS2uV7kFq');

    it('posts to the evaluations endpoint on the app URL', () => {
        expect(curl.split('\n')[0]).toBe('curl -X POST https://flags.example.com/api/evaluations \\');
    });

    it('sends the secret in the Authorization header only', () => {
        expect(curl).toContain('-H "Authorization: Bearer sk_Q7fK2vX9aLmN4pR8tY1wE6zB3cH5jD0gS2uV7kFq" \\');
        expect(curl.split('\n')[0]).not.toContain('sk_');
    });

    it('sends attributes as a JSON object', () => {
        const body = /-d '(.*)'$/.exec(curl)?.[1] ?? '';

        expect(JSON.parse(body)).toEqual({ attributes: { id: 'u_123' } });
    });
});
