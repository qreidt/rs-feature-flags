/** What an app pastes to read a connection's flags, with the connection's own values filled in. */
export function sdkSnippet(appUrl: string, clientKey: string): string {
    return [
        "import { createClient } from '@rs-feature-flags/sdk';",
        '',
        'const flags = createClient({',
        `    apiHost: '${appUrl}',`,
        `    clientKey: '${clientKey}',`,
        '});',
        'await flags.load();',
        '',
        "flags.isOn('flag-key', { id: user.id });",
    ].join('\n');
}
