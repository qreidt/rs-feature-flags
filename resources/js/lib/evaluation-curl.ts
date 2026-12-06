/** A call a backend's developer can paste into a shell to try a new key, with its own values filled in. */
export function evaluationCurl(appUrl: string, secret: string): string {
    return [
        `curl -X POST ${appUrl}/api/evaluations \\`,
        `  -H "Authorization: Bearer ${secret}" \\`,
        '  -H "Content-Type: application/json" \\',
        `  -d '{"attributes": {"id": "u_123"}}'`,
    ].join('\n');
}
