// Signs in and publishes as a person does through the browser: the session cookie, the CSRF token
// and the forms.
export class Admin {
    #cookies = new Map();

    constructor(url, { email, password, revision }) {
        this.url = url;
        this.email = email;
        this.password = password;
        this.revision = revision;
    }

    async #send(method, path, form) {
        const response = await fetch(`${this.url}${path}`, {
            method,
            redirect: 'manual',
            headers: {
                cookie: [...this.#cookies].map(([name, value]) => `${name}=${value}`).join('; '),
                'x-xsrf-token': decodeURIComponent(this.#cookies.get('XSRF-TOKEN') ?? ''),
            },
            body: form && new URLSearchParams(form),
            signal: AbortSignal.timeout(60_000),
        });
        await response.arrayBuffer();
        for (const cookie of response.headers.getSetCookie()) {
            const [pair] = cookie.split(';');
            this.#cookies.set(pair.slice(0, pair.indexOf('=')), pair.slice(pair.indexOf('=') + 1));
        }
        if (response.status >= 400) {
            throw new Error(`${method} ${path} answered ${response.status}`);
        }
    }

    async signIn() {
        await this.#send('GET', '/login');
        await this.#send('POST', '/login', { email: this.email, password: this.password });
        // Only a signed-in user gets this page rather than a redirect to the form.
        const page = await fetch(`${this.url}/flags`, {
            redirect: 'manual',
            headers: { cookie: [...this.#cookies].map(([name, value]) => `${name}=${value}`).join('; ') },
        });
        await page.arrayBuffer();
        if (page.status !== 200) {
            throw new Error(`signing in failed: /flags answered ${page.status}`);
        }
    }

    /** Publishes a new default value of `load-published`, which every environment serves. */
    async publish() {
        const flag = '/flags/load-published';
        await this.#send('PUT', `${flag}/default-value`, { default_value: `v${this.revision}` });
        await this.#send('POST', `${flag}/revisions/${this.revision}/publications`, {});
        this.revision += 1;
    }
}
